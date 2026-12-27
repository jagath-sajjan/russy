// Exercise reconciliation in both directions, then filter, rename and remove
// an off-screen room without depending on a live account.
use super::*;
use iced::advanced::widget::Tree;
use sync::RoomUpdates::Delta;

pub(super) fn exercise(scene: &App) {
    let mut app = App {
        client: scene.client.clone(),
        rooms: scene.rooms.clone(),
        width: scene.width,
        ..App::default()
    };
    app.index_rooms();
    let mut tree = Tree::new(app.view());
    for offset in [0., 2., 20., 1080., 1400., 16., 0.] {
        app.navigation.window = room_list::Window::at(offset * design::ROW_STEP, 550.);
        tree.diff(app.view());
    }
    let mut room = app.rooms.last().unwrap().clone();
    room.name = "Side project".into();
    room.space = false;
    room.id = "!side:example.org".into();
    room.unread = 7;
    let unread = app.navigation.home.unread;
    app.apply_rooms(Delta { changed: vec![room.clone()], removed: vec![] });
    assert_eq!(app.navigation.home.unread, unread + 7);
    let _ = app.update(Msg::Filter("Side project".into()));
    tree.diff(app.view());
    assert_eq!(app.first_room().unwrap().id, room.id);
    room.name = "Hiking".into();
    app.apply_rooms(Delta { changed: vec![room.clone()], removed: vec![] });
    tree.diff(app.view());
    assert!(app.first_room().is_none());
    assert_eq!(app.room_by_id(&room.id).unwrap().name, "Hiking");
    app.apply_rooms(Delta { changed: vec![], removed: vec![room.id.clone()] });
    assert!(app.room_by_id(&room.id).is_none());
    assert_eq!(app.navigation.home.unread, unread);
    let _ = app.update(Msg::Filter(String::new()));
    tree.diff(app.view());
    eprintln!("Room window, filter, incremental insert, rename and removal passed");
}
