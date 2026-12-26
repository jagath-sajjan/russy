use crate::auth::Outcome;
use matrix_sdk::{
    Client, Room, RoomMemberships,
    ruma::{
        RoomOrAliasId, UserId,
        api::client::room::create_room::v3::{CreationContent, Request},
        events::{StateEventType, space::child::SpaceChildEventContent},
        room::RoomType,
        serde::Raw,
    },
};

pub async fn join(client: Client, address: String) -> Outcome<()> {
    let id =
        RoomOrAliasId::parse(address.trim()).map_err(|_| "Use #alias:server or !room:server.")?;
    client
        .join_room_by_id_or_alias(&id, &[])
        .await
        .map(|_| ())
        .map_err(|_| "Could not join. Check the address and access rules.")
}

fn creation(name: String, space: bool) -> Outcome<Request> {
    if name.trim().is_empty() {
        return Err("Enter a name.");
    }
    let mut req = Request::new();
    req.name = Some(name.trim().to_string());
    if space {
        let mut content = CreationContent::new();
        content.room_type = Some(RoomType::Space);
        req.creation_content = Some(Raw::new(&content).map_err(|_| "Could not encode Space.")?);
    }
    Ok(req)
}

pub async fn create(
    client: Client,
    name: String,
    space: bool,
    parent: Option<Room>,
) -> Outcome<()> {
    let request = creation(name, space)?;
    if let Some(p) = &parent {
        let member = p
            .get_member(p.own_user_id())
            .await
            .ok()
            .flatten()
            .ok_or("Check your Space membership.")?;
        if !p.is_space() || !member.can_send_state(StateEventType::SpaceChild) {
            return Err("No permission to add channels here.");
        }
    }
    let child = client
        .create_room(request)
        .await
        .map_err(|_| "Could not create room.")?;
    if let Some(parent) = parent {
        parent
            .send_state_event_for_key(
                child.room_id(),
                SpaceChildEventContent::new(vec![parent.own_user_id().server_name().to_owned()]),
            )
            .await
            .map_err(|_| "Room created but could not link to Space. Find it in All.")?;
    }
    Ok(())
}

#[derive(Clone)]
pub struct Member {
    pub name: String,
    pub avatar: Option<String>,
    pub role: &'static str,
    pub invited: bool,
    pub id: String,
    pub power: String,
    pub kick: bool,
    pub ban: bool,
}

pub async fn members(room: Room) -> Outcome<Vec<Member>> {
    let all = room
        .members(RoomMemberships::JOIN | RoomMemberships::INVITE)
        .await
        .map_err(|_| "Could not load members.")?;
    let me = all
        .iter()
        .find(|m| m.user_id() == room.own_user_id())
        .ok_or("Membership unavailable.")?;
    let mut members: Vec<_> = all
        .iter()
        .map(|m| {
            let below = m.power_level() < me.power_level();
            let role = if m.can_send_state(StateEventType::RoomPowerLevels) {
                "Administrator"
            } else if m.can_ban() || m.can_kick() {
                "Moderator"
            } else {
                "Member"
            };
            use matrix_sdk::ruma::events::room::{
                member::MembershipState, power_levels::UserPowerLevel,
            };
            Member {
                role,
                name: m.name().to_owned(),
                avatar: m.avatar_url().map(ToString::to_string),
                invited: m.membership() == &MembershipState::Invite,
                id: m.user_id().to_string(),
                power: match m.power_level() {
                    UserPowerLevel::Infinite => "Creator".into(),
                    UserPowerLevel::Int(i) => i.to_string(),
                    _ => "Unknown".into(),
                },
                kick: below && me.can_kick(),
                ban: below && me.can_ban(),
            }
        })
        .collect();
    members.sort_by_cached_key(|m| (m.invited, m.name.to_lowercase()));
    Ok(members)
}

#[derive(Clone, Default)]
pub struct Account {
    pub name: Option<String>,
    pub avatar: Option<String>,
}
pub async fn account(client: Client) -> Account {
    use matrix_sdk::ruma::api::client::profile::{AvatarUrl, DisplayName};
    let Ok(profile) = client.account().fetch_user_profile().await else {
        return Account::default();
    };
    Account {
        name: profile.get_static::<DisplayName>().ok().flatten(),
        avatar: profile
            .get_static::<AvatarUrl>()
            .ok()
            .flatten()
            .map(|url| url.to_string()),
    }
}

#[derive(Clone, Copy)]
pub enum Change {
    Invite,
    Kick,
    Ban,
    Topic,
}

pub async fn change(room: Room, what: Change, value: String) -> Outcome<()> {
    let me = room
        .get_member(room.own_user_id())
        .await
        .ok()
        .flatten()
        .ok_or("Membership unavailable.")?;
    let denied = "Permission denied or membership changed.";
    if matches!(what, Change::Topic) {
        if !me.can_send_state(StateEventType::RoomTopic) {
            return Err(denied);
        }
        return room
            .set_room_topic(&value)
            .await
            .map(|_| ())
            .map_err(|_| "Topic update failed.");
    }
    let id = UserId::parse(value.trim()).map_err(|_| "Enter a full @user:server ID.")?;
    if matches!(what, Change::Invite) && me.can_invite() {
        return room
            .invite_user_by_id(&id)
            .await
            .map_err(|_| "Invitation failed.");
    }
    let target = room.get_member(&id).await.ok().flatten().ok_or(denied)?;
    if me.power_level() <= target.power_level() {
        return Err(denied);
    }
    match what {
        Change::Kick if me.can_kick() => room.kick_user(&id, None).await,
        Change::Ban if me.can_ban() => room.ban_user(&id, None).await,
        _ => return Err(denied),
    }
    .map_err(|_| denied)
}

#[test]
fn native_space_creation() {
    assert!(creation(" ".into(), false).is_err());
    let state = creation("Studio".into(), true)
        .unwrap()
        .creation_content
        .unwrap();
    assert_eq!(
        state.deserialize().unwrap().room_type,
        Some(RoomType::Space)
    );
}
pub async fn discover(client: Client, term: String) -> Outcome<Vec<(String, String)>> {
    let mut request =
        matrix_sdk::ruma::api::client::directory::get_public_rooms_filtered::v3::Request::new();
    request.limit = Some(30u32.into());
    if !term.trim().is_empty() {
        request.filter.generic_search_term = Some(term)
    }
    let response = client
        .public_rooms_filtered(request)
        .await
        .map_err(|_| "Directory unavailable on this server.")?;
    Ok(response
        .chunk
        .into_iter()
        .map(|c| {
            let addr = c
                .canonical_alias
                .map(|a| a.to_string())
                .unwrap_or_else(|| c.room_id.to_string());
            (c.name.unwrap_or_else(|| "Unnamed".into()), addr)
        })
        .collect())
}

/// Cached membership capabilities. The server still authorizes each operation.
#[derive(Clone, Copy, Default)]
pub struct Rights {
    pub send: bool,
    pub react: bool,
    pub own: bool,
    pub others: bool,
    pub invite: bool,
    pub topic: bool,
}
pub async fn rights(room: Room) -> Rights {
    use matrix_sdk::ruma::events::MessageLikeEventType;
    let Ok(Some(me)) = room.get_member_no_sync(room.own_user_id()).await else {
        return Rights::default();
    };
    Rights {
        send: me.can_send_message(MessageLikeEventType::RoomMessage),
        react: me.can_send_message(MessageLikeEventType::Reaction),
        own: me.can_redact_own(),
        others: me.can_redact_other(),
        invite: me.can_invite(),
        topic: me.can_send_state(StateEventType::RoomTopic),
    }
}
