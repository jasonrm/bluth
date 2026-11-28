use crate::datastar::Action;

define_url!(SearchUrl, "/search");
define_url!(UserPageUrl, "/users", user_id: u64);
define_url!(ItemDetailUrl, "/items/detail", item_id: u64, active: bool);
define_url!(NamedUrl, "/items", name: String);

#[test]
fn static_url_pattern_and_action() {
    assert_eq!(SearchUrl::PATTERN, "/search");
    assert_eq!(SearchUrl.path(), "/search");
    assert_eq!(Action::Post(SearchUrl).to_string(), "@post('/search')");
}

#[test]
fn single_and_multi_param_urls() {
    assert_eq!(UserPageUrl::PATTERN, "/users/{user_id}");
    let user = UserPageUrl::new(12345);
    assert_eq!(user.path(), "/users/12345");
    assert_eq!(user.user_id, 12345);
    assert_eq!(Action::Delete(user).to_string(), "@delete('/users/12345')");

    let detail = ItemDetailUrl::new(5333, true);
    assert_eq!(ItemDetailUrl::PATTERN, "/items/detail/{item_id}/{active}");
    assert_eq!(detail.path(), "/items/detail/5333/true");
}

#[test]
fn url_encodes_path_segments() {
    assert_eq!(NamedUrl::PATTERN, "/items/{name}");
    let url = NamedUrl::new("a/b c?d".into());
    assert_eq!(url.path(), "/items/a%2Fb%20c%3Fd");
}
