use crate::datastar::{Action, Event, On};
use crate::el::a;
use crate::{FromRouteParts, HttpMethod, MethodRoute, Route, attr};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Route)]
#[route(POST "/search")]
struct SearchUrl;

#[derive(Debug, Clone, PartialEq, Eq, Route)]
#[route(GET "/users/{user_id}/posts/{post_id}")]
struct UserPostUrl {
    user_id: u64,
    post_id: u64,
    #[query]
    tab: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Route)]
#[route("/items/{name}")]
struct NamedItemUrl {
    name: String,
    #[query(name = "p")]
    page: u32,
}

#[test]
fn static_method_route_pattern_method_and_action() {
    assert_eq!(SearchUrl::PATTERN, "/search");
    assert_eq!(SearchUrl::METHOD, HttpMethod::Post);
    assert_eq!(SearchUrl.path(), "/search");
    assert_eq!(
        a(On::new(Event::Click, SearchUrl), "go").to_string(),
        r#"<a data-on:click="@post('/search')">go</a>"#
    );
}

#[test]
fn mid_path_params_and_optional_query_roundtrip() {
    assert_eq!(UserPostUrl::PATTERN, "/users/{user_id}/posts/{post_id}");
    assert_eq!(UserPostUrl::METHOD, HttpMethod::Get);

    let without_query = UserPostUrl::new(42, 7, None);
    assert_eq!(without_query.path(), "/users/42/posts/7");
    assert_eq!(
        a(attr::href(&without_query), "post").to_string(),
        r#"<a href="/users/42/posts/7">post</a>"#
    );

    let with_query = UserPostUrl {
        user_id: 42,
        post_id: 7,
        tab: Some("a & b".to_owned()),
    };
    assert_eq!(with_query.path(), "/users/42/posts/7?tab=a%20%26%20b");

    let parsed =
        UserPostUrl::from_route_parts(&[("user_id", "42"), ("post_id", "7")], "tab=a%20%26%20b")
            .expect("parse route");
    assert_eq!(parsed, with_query);

    let parsed_plus =
        UserPostUrl::from_route_parts(&[("user_id", "42"), ("post_id", "7")], "tab=a+%26+b")
            .expect("parse plus query");
    assert_eq!(parsed_plus, with_query);
}

#[test]
fn method_agnostic_route_encodes_segments_and_required_query() {
    let url = NamedItemUrl {
        name: "a/b c?d".to_owned(),
        page: 3,
    };
    assert_eq!(NamedItemUrl::PATTERN, "/items/{name}");
    assert_eq!(url.path(), "/items/a%2Fb%20c%3Fd?p=3");
    assert_eq!(
        Action::Delete(&url).to_string(),
        "@delete('/items/a%2Fb%20c%3Fd?p=3')"
    );

    let parsed = NamedItemUrl::from_route_parts(&[("name", "a%2Fb%20c%3Fd")], "p=3")
        .expect("parse named");
    assert_eq!(parsed, url);
}
