//! Initiate a comparison with a specific device on our own account. All
//! verification protocol transitions and trust decisions belong to the SDK.
use crate::auth::Outcome;
use futures_util::StreamExt;
use matrix_sdk::{
    Client,
    encryption::verification::{SasState, VerificationRequestState},
    ruma::{DeviceId, events::key::verification::VerificationMethod},
};
use tokio::{
    sync::oneshot,
    time::{Duration, timeout},
};

pub async fn verify(
    client: Client,
    id: String,
    display: impl FnOnce(String),
    mut decision: oneshot::Receiver<bool>,
) -> Outcome<()> {
    let user = client.user_id().ok_or("Sign in first.")?;
    let id = <&DeviceId>::from(id.as_str());
    if Some(id) == client.device_id() {
        return Err("Choose a different device.");
    }
    let err = "Could not verify this device. Try again after sync.";
    let device = client
        .encryption()
        .get_device(user, id)
        .await
        .map_err(|_| err)?
        .ok_or(err)?;
    let request = device
        .request_verification_with_methods(vec![VerificationMethod::SasV1])
        .await
        .map_err(|_| err)?;
    let run = async {
        let mut changes = request.changes();
        let sas = loop {
            match request.state() {
                VerificationRequestState::Ready { .. } => {
                    break request.start_sas().await.map_err(|_| err)?.ok_or(err)?;
                }
                VerificationRequestState::Transitioned { verification } => {
                    break verification.sas().ok_or(err)?;
                }
                VerificationRequestState::Cancelled(_) => return Err("Verification cancelled."),
                _ => {}
            }
            tokio::select! {_=&mut decision=>return Err("Verification cancelled."),v=changes.next()=>{v.ok_or(err)?;}}
        };
        if !sas.is_self_verification() || sas.other_device().device_id() != id {
            return Err("Device does not match the request.");
        }
        let mut stages = sas.changes();
        if !sas.we_started() {
            sas.accept().await.map_err(|_| err)?;
        }
        let mut display = Some(display);
        let mut answered = false;
        loop {
            match sas.state() {
                SasState::KeysExchanged { decimals, .. } => {
                    if let Some(show) = display.take() {
                        let code = if let Some(emoji) = sas.emoji() {
                            emoji
                                .iter()
                                .map(|e| format!("{} {}", e.symbol, e.description))
                                .collect::<Vec<_>>()
                                .join("   ")
                        } else {
                            format!("{}   {}   {}", decimals.0, decimals.1, decimals.2)
                        };
                        show(code);
                    }
                }
                SasState::Done {
                    verified_devices, ..
                } => {
                    return if answered && verified_devices.iter().any(|d| d.device_id() == id) {
                        Ok(())
                    } else {
                        Err(err)
                    };
                }
                SasState::Cancelled(_) => return Err("Verification cancelled."),
                _ => {}
            }
            tokio::select! {
            value=&mut decision,if !answered=>{
            if value==Ok(true) && display.is_none(){
            sas.confirm().await.map_err(|_|err)?;answered=true;
            }else{
            if value==Ok(false){let _=sas.mismatch().await;}
            return Err("Verification cancelled.");
            }
            }
            v=stages.next()=>{v.ok_or(err)?;}
            }
        }
    };
    let result = timeout(Duration::from_secs(120), run)
        .await
        .unwrap_or(Err("Verification expired. Start again."));
    if result.is_err() {
        let _ = request.cancel().await;
    }
    result
}
