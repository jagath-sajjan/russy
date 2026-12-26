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
        EncryptionState::Encrypted => "E2EE room",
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

pub fn warning(event: &EventTimelineItem) -> &'static str {
    if event.send_state().is_some() {
        return "";
    }
    match event.get_shield(true) {
        TimelineEventShieldState::Red { .. } => " • authenticity warning",
        TimelineEventShieldState::Grey { .. } => " • unverified",
        _ => "",
    }
}

pub async fn status(client: Client) -> String {
    let crypto = client.encryption();
    let signed = crypto
        .cross_signing_status()
        .await
        .is_some_and(|keys| keys.is_complete());
    format!(
        "Device trust   {:?}\nCross-signing keys   {}\nBackup   {:?}\nRecovery   {:?}",
        crypto.verification_state().get(),
        if signed { "available" } else { "incomplete" },
        crypto.backups().state(),
        crypto.recovery().state()
    )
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
