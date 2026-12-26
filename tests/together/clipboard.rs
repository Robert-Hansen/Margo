use crate::*;
use margo_app::clipboard::*;

#[test]
fn off_until_turned_on_and_forgets_when_turned_off() {
    let mut s = init();
    s.layouts[0] = vec![layout::sized(KIND, 8, 6)];
    let id = s.layouts[0][0].id;
    watch(&s);
    assert!(!STORE.lock().unwrap().on);
    let mut rt = rune::Runtime::new(s, overlay, (2560., 720.), rune::Env::new(true, 1.));
    rt.frame(0.);
    testing::tap(&mut rt, &format!("clip-on-{id}"));
    {
        let mut store = STORE.lock().unwrap();
        assert!(store.on);
        for t in ["one", "two", "  ", "one"] {
            store.add(t.into())
        }
        let all: Vec<_> = store.items.iter().map(|i| i.1.as_str()).collect();
        assert_eq!(all, ["one", "two"]);
    }
    rt.state.status = "x".into();
    let clear = format!("clip-clear-{id}");
    testing::tap(&mut rt, &clear);
    assert_eq!(STORE.lock().unwrap().items.len(), 2);
    testing::hold(&mut rt, &clear);
    assert!(STORE.lock().unwrap().items.is_empty());
    STORE.lock().unwrap().add("secret".into());
    testing::tap(&mut rt, &format!("clip-off-{id}"));
    let store = STORE.lock().unwrap();
    assert!(!store.on && store.items.is_empty());
}
