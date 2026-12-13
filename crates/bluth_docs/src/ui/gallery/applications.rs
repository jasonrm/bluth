use bluth::Html;
use bluth_ui::ButtonLink;

use super::Line;
use crate::ui::{UiUrl, jobs::JobsUrl, subscriptions::SubscriptionsUrl};

pub(super) fn preview() -> impl Html {
    Line((
        ButtonLink::new(UiUrl, "Settings and validation"),
        ButtonLink::new(SubscriptionsUrl, "Subscriptions and commands"),
        ButtonLink::new(JobsUrl, "Live jobs and pagination"),
    ))
}
