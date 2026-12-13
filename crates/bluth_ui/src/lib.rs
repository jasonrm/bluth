//! Typed controls for server-rendered Bluth applications.
//!
//! Supply typed keys from the surrounding component's signals. The application
//! owns state and validation policy; controls own DOM relationships and actions.
//!
//! ```
//! use bluth::{Route, Signals};
//! use bluth_ui::{Card, CardContent, InputKind, Popover, Switch, ValidatedField};
//!
//! #[derive(Default, Signals)]
//! struct Preferences {
//!     email: String,
//!     error: String,
//!     options: bool,
//!     enabled: bool,
//! }
//!
//! #[derive(Route)]
//! #[route(POST "/validate")]
//! struct ValidateUrl;
//!
//! let email = ValidatedField {
//!     kind: InputKind::Email,
//!     ..ValidatedField::new("Email", Preferences::EMAIL, Preferences::ERROR, ValidateUrl)
//! };
//! let options = Popover::new(Preferences::OPTIONS, "Options",
//!     Switch::new(Preferences::ENABLED, "Notifications"));
//! let card = Card::new(CardContent::new((email, options)));
//! assert!(card.to_string().contains("data-bind=\"email\""));
//! ```

use bluth::datastar::IntoAction;

struct BorrowedAction<'a, A>(&'a A);

impl<A: IntoAction> IntoAction for BorrowedAction<'_, A> {
    fn write_action(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.write_action(f)
    }
}

pub mod alert;
pub mod autocomplete;
pub mod badge;
pub mod button;
pub mod card;
pub mod collection;
pub mod command;
pub mod disclosure;
pub mod form;
pub mod modal;
pub mod nav;
pub mod popover;
pub mod sheet;
pub mod table;
pub mod toast;
pub mod toolbar;

/// Preflight-free component utilities and theme tokens, generated at build time.
pub const STYLESHEET: &str = include_str!(concat!(env!("OUT_DIR"), "/assets/styles.css"));

pub use alert::{Alert, AlertVariant, NoticeSlot};
pub use autocomplete::{Autocomplete, Lookup, Suggestion, Suggestions};
pub use badge::{Badge, BadgeVariant};
pub use button::{
    AriaBool, Button, ButtonLink, ButtonSize, ButtonVariant, Pending, Pressed, SubmitButton,
    Switch, TextLink, TextLinkSize,
};
pub use card::{Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle};
pub use collection::{BulkActions, Pager, Selection, SortDirection, SortHeader};
pub use command::{
    CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList, CommandPanel,
};
pub use disclosure::{Collapsible, Skeleton, SkeletonShape};
pub use form::{
    CheckboxField, ControlSize, ControlStyle, Field, FieldHint, Form, InputKind, NumberInput,
    SearchField, Select, SelectOption, SliderInput, SubPanel, TextInput, Textarea, ValidatedField,
};
pub use modal::{Confirmation, Dialog, Modal, ModalBody, ModalFooter, ModalHeader};
pub use nav::{
    CursorPager, EmptyState, LoadingState, PageHeader, PageHeading, PagerLinks, Separator,
    SidebarGroup, SidebarLink, StatCard, TabBar, TabLink,
};
pub use popover::{
    DropdownMenu, MenuItem, MenuItemVariant, MenuLabel, MenuSeparator, Popover, PopoverAlign,
};
pub use sheet::{Sheet, SheetBody, SheetFooter, SheetHeader, SheetSide, SheetSize};
pub use table::{DataTable, Row, TableInner, Td, Th};
pub use toast::{Toast, ToastContent, ToastSlot};
pub use toolbar::{Toolbar, Tooltip};
