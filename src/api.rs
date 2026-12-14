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
    Bindings,
    SaveBindings {
        rules: Vec<crate::shortcuts::Rule>,
    },
    Enable {
        rules: Vec<crate::shortcuts::Rule>,
        link: Option<Link>,
    },
    Disable,
    #[serde(skip)]
    Recall {
        name: String,
        link: Link,
    },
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
        let rules = json!([
            {"trigger":{"code":263,"mods":0},"action":{"kind":"keys","chord":{"code":49,"mods":8}}},
            {"trigger":{"code":256,"mods":4},"action":{"kind":"profile","name":"Reading"}}
        ]);
        let request = json!({"op":"enable","id":4,"rules":rules,"link":"usb"});
        let msg: Message = serde_json::from_value(request).unwrap();
        let Request::Enable { rules, .. } = msg.request else {
            panic!("Wrong request kind")
        };
        assert_eq!(rules.len(), 2);
        crate::shortcuts::validate(&rules).unwrap();
        for raw in [
            json!({"op":"recall","id":0,"link":"usb","name":"Reading"}),
            json!({"op":"raw","id":1}),
            json!({"op":"apply","id":1,"scene":scene,"location":42,"link":"bluetooth"}),
            json!({"op":"save","id":1,"name":"bad","scene":{}}),
        ] {
            assert!(serde_json::from_value::<Message>(raw).is_err());
        }
    }
}
