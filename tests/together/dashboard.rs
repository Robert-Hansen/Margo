use crate::*;
use margo_app::dashboard::*;

fn sample() -> Deck {
    let mut s = init();
    s.layouts = (0..3).map(|p| layout::preset(p, &DEFAULT, true)).collect();
    s.panel = 2;
    s
}

#[test]
fn refreshing_values_keeps_sensor_search_open() {
    let mut rt = rune::Runtime::new(sample(), view, (1120., 720.), rune::Env::new(true, 1.));
    rt.frame(0.);
    rt.frame(0.016);
    // At its top, as the name of the processor below the menu can take several lines.
    let [left, top, w, _] = rt.presented("sensor-field-0").unwrap().0;
    let (x, y) = (left + w / 2., top + 14.);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.016);
    assert!(rt.state.sensors[0].is_open());
    rt.paste("GPU");
    rt.frame(0.016);
    let selected = rt.state.options.sensors[0][0];
    for temp in [42., 56.] {
        rt.state.data.gpu = [Some(temp), Some(64.)];
        rt.invalidate();
        rt.frame(0.016);
        assert!(rt.state.sensors[0].is_open());
        assert_eq!(rt.state.sensors[0].search().text, "GPU");
        assert_eq!(rt.state.options.sensors[0][0], selected);
        assert_eq!(
            sensor_label(&rt.state, 0, "GPU temperature"),
            format!("GPU temperature    {temp}°C")
        );
    }
}

#[test]
fn mixer_controls() {
    let mut s = sample();
    s.options.scroll = false;
    for i in 0..5 {
        s.data.channels.push(telemetry::Channel {
            id: format!("test{i}"),
            name: format!("App {i}"),
            level: 0.4,
            muted: false,
        })
    }
    let mut rt = rune::Runtime::new(s, overlay, (2560., 720.), rune::Env::new(true, 1.));
    rt.frame(0.);
    for (key, index) in [("mixer-prev", 2), ("mixer-next", 0)] {
        let (x, y) = rt.find(key).unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.016);
        assert_eq!(rt.state.mixer, index);
    }
    rt.state.options.scroll = true;
    rt.invalidate();
    rt.frame(0.016);
    assert!(rt.find("mixer-list").is_some());
    assert!(rt.find("mixer-next").is_none());
}
