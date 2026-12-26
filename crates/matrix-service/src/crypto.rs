use crate::auth::Outcome;
use matrix_sdk::{
    Client, EncryptionState, Room,
    encryption::{BackupDownloadStrategy, EncryptionSettings},
};
use matrix_sdk_ui::timeline::{EventTimelineItem, TimelineEventShieldState};

pub fn settings() -> EncryptionSettings {
    EncryptionSettings {
        auto_enable_cross_signing: true,
        auto_enable_backups: false,
        backup_download_strategy: BackupDownloadStrategy::AfterDecryptionFailure,
    }
}

pub fn label(room: &Room) -> &'static str {
    match room.encryption_state() {
        EncryptionState::Encrypted => "End-to-end encrypted room",
        EncryptionState::NotEncrypted => "Unencrypted room",
        _ => "Encryption unknown",
    }
}

fn known(state: EncryptionState) -> Outcome<()> {
    match state {
        EncryptionState::Encrypted | EncryptionState::NotEncrypted => Ok(()),
        _ => Err("Encryption state unknown. Wait for sync and retry."),
    }
}

pub async fn check(room: &Room) -> Outcome<()> {
    let state = room
        .latest_encryption_state()
        .await
        .map_err(|_| "Could not check room encryption.")?;
    known(state)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Warning {
    pub serious: bool,
    pub reason: &'static str,
}
pub fn warning(event: &EventTimelineItem) -> Option<Warning> {
    use matrix_sdk_ui::timeline::TimelineEventShieldStateCode::*;
    let (serious, code) = match event.get_shield(true) {
        TimelineEventShieldState::Red { code } => (true, code),
        TimelineEventShieldState::Grey { code } => (false, code),
        TimelineEventShieldState::None => return None,
    };
    Some(Warning {
        serious,
        reason: match code {
            AuthenticityNotGuaranteed => {
                "There is not enough information to confirm who sent this message."
            }
            UnknownDevice => "The sending device is unknown to this session.",
            UnsignedDevice => "The sender has not verified the sending device.",
            UnverifiedIdentity => "You have not verified this sender’s identity.",
            VerificationViolation => {
                "The sender’s previously verified identity has changed. Verify it again."
            }
            MismatchedSender => "The encryption session belongs to a different sender.",
            SentInClear => "This message was sent unencrypted in an encrypted room.",
        },
    })
}

#[derive(Clone)]
pub struct Device {
    pub id: String,
    pub name: String,
    pub verified: Option<bool>,
    pub current: bool,
}
#[derive(Clone, Default)]
pub struct Status {
    pub trust: &'static str,
    pub signing: &'static str,
    pub backup: &'static str,
    pub can_enable_backup: bool,
    pub recovery: &'static str,
    pub devices: Option<Vec<Device>>,
}

pub async fn status(client: Client) -> Status {
    use matrix_sdk::encryption::{
        VerificationState, backups::BackupState, recovery::RecoveryState,
    };
    let crypto = client.encryption();
    let signed = crypto
        .cross_signing_status()
        .await
        .is_some_and(|keys| keys.is_complete());
    let trust = match crypto.verification_state().get() {
        VerificationState::Verified => "Verified",
        VerificationState::Unverified => "Unverified",
        VerificationState::Unknown => "Unknown",
    };
    let devices = if let (Some(user), Ok(list)) = (client.user_id(), client.devices().await) {
        let known = crypto.get_user_devices(user).await.ok();
        Some(
            list.devices
                .into_iter()
                .map(|d| Device {
                    current: Some(d.device_id.as_ref()) == client.device_id(),
                    verified: known
                        .as_ref()
                        .and_then(|map| map.get(&d.device_id))
                        .map(|d| d.is_verified()),
                    id: d.device_id.to_string(),
                    name: d.display_name.unwrap_or_else(|| "Unnamed device".into()),
                })
                .collect(),
        )
    } else {
        None
    };
    let backup = crypto.backups().state();
    Status {
        trust,
        signing: if signed {
            "Keys available"
        } else {
            "Keys incomplete"
        },
        devices,
        can_enable_backup: matches!(backup, BackupState::Unknown),
        backup: match backup {
            BackupState::Unknown => "Unknown on this device",
            BackupState::Enabled => "Enabled",
            BackupState::Downloading => "Downloading",
            BackupState::Creating => "Creating",
            BackupState::Enabling => "Enabling",
            BackupState::Resuming => "Resuming",
            BackupState::Disabling => "Disabling",
        },
        recovery: match crypto.recovery().state() {
            RecoveryState::Enabled => "Secrets available",
            RecoveryState::Disabled => "Disabled",
            RecoveryState::Unknown => "Unknown",
            RecoveryState::Incomplete => "Some secrets missing",
        },
    }
}
pub async fn revoke(client: Client, id: String) -> Outcome<()> {
    if client.device_id().is_none_or(|d| d.as_str() == id) {
        return Err("Use Sign out on this device.");
    }
    client.delete_devices(&[id.into()],None).await.map(|_|()).map_err(|_|"Could not sign out the device. Your server may require re-authentication in another client.")
}

pub async fn recover(client: Client, key: String) -> Outcome<()> {
    client
        .encryption()
        .recovery()
        .recover(key.trim())
        .await
        .map_err(|_| "Could not recover keys. Check your recovery key and server.")
}

#[test]
fn unknown_encryption_blocks_sending() {
    assert!(known(EncryptionState::Unknown).is_err());
    assert!(known(EncryptionState::Encrypted).is_ok());
}

pub async fn backup(client: Client) -> Outcome<()> {
    client
        .encryption()
        .recovery()
        .enable_backup()
        .await
        .map_err(|_| "Could not enable backup. Recover existing keys first.")
}
