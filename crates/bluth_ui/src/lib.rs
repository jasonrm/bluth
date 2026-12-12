use bluth::datastar::IntoAction;

struct BorrowedAction<'a, A>(&'a A);

impl<A: IntoAction> IntoAction for BorrowedAction<'_, A> {
    fn write_action(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.write_action(f)
    }
}

pub mod alert;
pub mod badge;
pub mod button;
pub mod card;
pub mod command;
pub mod disclosure;
pub mod form;
pub mod modal;
pub mod nav;
pub mod popover;
pub mod sheet;
pub mod table;
pub mod toast;

/// Preflight-free component utilities and theme tokens, generated at build time.
pub const STYLESHEET: &str = include_str!(concat!(env!("OUT_DIR"), "/assets/styles.css"));

pub use alert::{Alert, AlertStyle, AlertVariant, NoticeSlot};
pub use badge::{Badge, BadgeStyle, BadgeVariant};
pub use button::{
    AriaBool, Button, ButtonLink, ButtonSize, ButtonVariant, Pending, SubmitButton, Switch,
    TextLink, TextLinkSize, TextLinkStyle,
};
pub use card::{Card, CardContent, CardDescription, CardFooter, CardHeader, CardStyle, CardTitle};
pub use command::{
    CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandItemStyle, CommandList,
    CommandPanel,
};
pub use disclosure::{Collapsible, Skeleton, SkeletonShape, SkeletonStyle};
pub use form::{
    AssignInputValue, CheckboxField, ClampExpr, ClampedSliderInput, ControlSize, ControlStyle,
    Field, FieldHint, InputKind, InputStyle, NumberInput, Select, SelectOption, SelectStyle,
    SliderInput, SubPanel, TextInput, Textarea, ValidatedField,
};
pub use modal::{Dialog, Modal, ModalBody, ModalFooter, ModalHeader};
pub use nav::{
    CursorPager, EmptyState, LoadingState, PageHeader, PageHeading, PagerLinks, Separator,
    SidebarGroup, SidebarLink, SidebarLinkStyle, StatCard, TabBar, TabLink, TabLinkStyle,
};
pub use popover::{
    DropdownMenu, MenuItem, MenuItemStyle, MenuItemVariant, MenuLabel, MenuSeparator, Popover,
    PopoverAlign, PopoverPanelStyle,
};
pub use sheet::{Sheet, SheetBody, SheetFooter, SheetHeader, SheetSide, SheetSize, SheetStyle};
pub use table::{DataTable, TableInner, Td, Th};
pub use toast::{Toast, ToastContent, ToastSlot, ToastStyle};
