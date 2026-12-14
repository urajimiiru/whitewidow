use crate::protocol::{Link, Scene};
use serde::Deserialize;
#[derive(Deserialize)]
pub struct Message {
    pub id: u32,
    #[serde(flatten)]
    pub request: Request,
}
#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "lowercase", deny_unknown_fields)]
pub enum Request {
    Scan,
    Profiles,
    Save {
        name: String,
        scene: Scene,
    },
    Delete {
        name: String,
    },
    Apply {
        link: Link,
        location: u32,
        scene: Scene,
    },
    Ready,
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::sample;
    use serde_json::json;
    #[test]
    fn editor_requests_are_typed() {
        let ready: Message = serde_json::from_str(r#"{"op":"ready","id":1}"#).unwrap();
        assert_eq!(ready.id, 1);
        assert!(matches!(ready.request, Request::Ready));
        let scene = sample();
        let apply = json!({"op":"apply","id":2,"scene":scene,"location":42,"link":"usb"});
        let msg: Message = serde_json::from_value(apply).unwrap();
        assert!(matches!(
            msg.request,
            Request::Apply {
                link: Link::Usb,
                location: 42,
                ..
            }
        ));
        for raw in [
            json!({"op":"raw","id":1}),
            json!({"op":"apply","id":1,"scene":scene,"location":42,"link":"bluetooth"}),
            json!({"op":"save","id":1,"name":"bad","scene":{}}),
        ] {
            assert!(serde_json::from_value::<Message>(raw).is_err());
        }
    }
}
