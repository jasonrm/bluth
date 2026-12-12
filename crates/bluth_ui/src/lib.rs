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
    AriaBool, Button, ButtonLink, ButtonSize, ButtonStyle, ButtonVariant, SignalSwitchAttrs,
    SubmitButton, Switch, TextLink, TextLinkSize, TextLinkStyle,
};
pub use card::{Card, CardContent, CardDescription, CardFooter, CardHeader, CardStyle, CardTitle};
pub use command::{
    CommandDialog, CommandEmpty, CommandGroup, CommandHost, CommandInput, CommandItem,
    CommandItemStyle, CommandList,
};
pub use disclosure::{Collapsible, Skeleton, SkeletonShape, SkeletonStyle};
pub use form::{
    AssignInputValue, CheckboxField, ClampExpr, ClampedSliderInput, ControlSize, ControlStyle,
    Field, FieldHint, InputStyle, NumberInput, Select, SelectOption, SelectStyle, SliderInput,
    SubPanel, TextInput, Textarea,
};
pub use modal::{BackdropDismiss, ModalBody, ModalDialog, ModalFooter, ModalHeader, ModalHost};
pub use nav::{
    CursorPager, EmptyState, LoadingState, PageHeader, PageHeading, PagerLinks, Separator,
    SidebarGroup, SidebarLink, SidebarLinkStyle, StatCard, TabBar, TabLink, TabLinkStyle,
};
pub use popover::{
    DropdownMenu, EscapeClose, MenuItem, MenuItemStyle, MenuItemVariant, MenuLabel, MenuSeparator,
    Popover, PopoverAlign, PopoverDismissAttrs, PopoverPanelStyle,
};
pub use sheet::{
    SheetBackdropStyle, SheetBody, SheetDialog, SheetFooter, SheetHeader, SheetHost, SheetSide,
    SheetSize, SheetStyle,
};
pub use table::{DataTable, TableInner, Td, Th};
pub use toast::{Toast, ToastContent, ToastSlot, ToastStyle};
