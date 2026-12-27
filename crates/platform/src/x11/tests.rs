use super::*;
use x11rb::protocol::xproto::{CreateWindowAux, PropMode, WindowClass};

/// A window of this test, on a line of its own like another program.
fn window(x: &Server, listens: bool) -> Window {
    let w = x.link.generate_id().unwrap();
    x.link
        .create_window(
            0,
            w,
            x.root,
            0,
            0,
            200,
            100,
            0,
            WindowClass::INPUT_OUTPUT,
            0,
            &CreateWindowAux::new(),
        )
        .unwrap();
    if listens {
        let kinds = [x.names._NET_WM_PING];
        let (name, kind) = (x.names.WM_PROTOCOLS, AtomEnum::ATOM);
        x.link
            .change_property32(PropMode::REPLACE, w, name, kind, &kinds)
            .unwrap();
    }
    x.link.sync().unwrap();
    w
}

#[test]
fn a_window_that_answers_does_not_hang() {
    let Some(other) = Server::open() else { return };
    let (good, bad) = (window(&other, true), window(&other, true));
    let mute = window(&other, false);
    let mut asker = Asker::open();
    let all = [good, bad, mute];
    assert!(asker.silent(&all).is_empty());
    other.link.sync().unwrap();
    // The good one sends the question back to the root window.
    while let Some(event) = other.link.poll_for_event().unwrap() {
        if let Event::ClientMessage(mut e) = event
            && e.window == good
        {
            e.window = other.root;
            let mask = EventMask::SUBSTRUCTURE_NOTIFY | EventMask::SUBSTRUCTURE_REDIRECT;
            other.link.send_event(false, other.root, mask, e).unwrap();
        }
    }
    other.link.sync().unwrap();
    asker.server.as_ref().unwrap().link.sync().unwrap();
    // As if the question was asked long ago.
    let long = Instant::now().checked_sub(PATIENCE * 2).unwrap();
    for at in asker.open.values_mut() {
        *at = long
    }
    assert_eq!(asker.silent(&all), [bad]);
    assert!(asker.silent(&[good]).is_empty());
}

#[test]
fn knows_its_own_window() {
    let Some(other) = Server::open() else { return };
    let w = window(&other, false);
    let x = server().unwrap();
    if !x.exact {
        assert_eq!(x.process(w), None);
        let (name, own) = (x.names._NET_WM_PID, [std::process::id()]);
        other
            .link
            .change_property32(PropMode::REPLACE, w, name, AtomEnum::CARDINAL, &own)
            .unwrap();
        other.link.sync().unwrap();
    }
    assert_eq!(x.process(w), Some(std::process::id()));
    assert!(!x.full(w));
    assert!(desktop_pointer().is_some());
}

#[test]
fn counts_pictures_of_another_program() {
    let (Some(other), Some(counter)) = (Server::open(), Counter::open()) else {
        return;
    };
    let w = window(&other, false);
    other.link.map_window(w).unwrap();
    let depth = other.link.get_geometry(w).unwrap().reply().unwrap().depth;
    let picture = other.link.generate_id().unwrap();
    other
        .link
        .create_pixmap(depth, picture, w, 200, 100)
        .unwrap();
    other.link.sync().unwrap();
    counter.add(w, 7);
    for i in 0..5 {
        other
            .link
            .present_pixmap(
                w,
                picture,
                i,
                x11rb::NONE,
                x11rb::NONE,
                0,
                0,
                x11rb::NONE,
                x11rb::NONE,
                x11rb::NONE,
                present::Option::ASYNC.into(),
                0,
                0,
                0,
                &[],
            )
            .unwrap()
            .check()
            .unwrap();
        std::thread::sleep(Duration::from_millis(40))
    }
    let mut seen = Vec::new();
    assert!(counter.read(|process, at| seen.push((process, at))));
    assert!(
        !seen.is_empty() && seen.iter().all(|s| s.0 == 7),
        "{seen:?}"
    );
    counter.retain(|_| false);
    assert!(counter.windows.lock().unwrap().is_empty());
}
