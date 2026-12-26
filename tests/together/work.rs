use crate::*;
use margo_app::work::*;

#[test]
fn device_choices_survive_restart() {
    let mut s = init();
    layout::drive_scene(&mut s);
    let drive = s.layouts[0][0].id;
    s.layouts[0].push(layout::preset(0, &DEFAULT, true)[0]);
    layout::select(&mut s, 1);
    devices::change(&mut s, 0, 1, Some("thread-3"), Some(1));
    let sensor = s.layouts[0][1].id;
    let cfg = Config::from([
        (drive, ("N:\\".to_owned(), 0)),
        (sensor, s.work.config(sensor).unwrap()),
    ]);
    let mut grid = vec![];
    s.layouts[0].remove(0);
    // Keep the device slots on separate screens.
    layout::drive_scene(&mut s);
    s.layouts[0][0].id = drive;
    s.layouts[1] = vec![layout::preset(0, &DEFAULT, true)[0]];
    s.layouts[1][0].id = sensor;
    layout::encode(&s.layouts, &mut grid);
    let mut d = init();
    d.layouts = layout::decode(&grid).unwrap();
    d.work.restore(
        &d.layouts,
        &serde_json::from_slice(&serde_json::to_vec(&cfg).unwrap()).unwrap(),
    );
    d.data.drives = vec![("C:\\".into(), 1, 2), ("N:\\".into(), 3, 4)];
    assert_eq!(devices::drive(&d, drive, 0).unwrap().1, 3);
    d.data.drives.pop();
    assert!(devices::drive(&d, drive, 0).is_none());
    assert_eq!(devices::readings(&d, sensor, 0).0[1], "thread-3");
    assert_eq!(devices::readings(&d, sensor, 0).1, 2);
}
