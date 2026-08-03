use screenctl::window::{WindowInfo, resolve_point};

#[test]
fn resolves_relative_point_against_window_origin() {
    let window = WindowInfo {
        id: 1,
        title: "test".into(),
        process_id: 1,
        process_name: None,
        x: 100,
        y: 200,
        client_x: 110,
        client_y: 230,
        width: 800,
        height: 600,
        client_width: 780,
        client_height: 560,
        visible: true,
        minimized: false,
    };

    assert_eq!(resolve_point(Some(&window), 20, 30, true), (130, 260));
    assert_eq!(resolve_point(Some(&window), 20, 30, false), (20, 30));
}
