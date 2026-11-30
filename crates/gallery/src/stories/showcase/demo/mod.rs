//! Fernhill, the operations console of a fictional data platform, built
//! from every iced-cube component: jobs fed by a simulated worker through
//! channels, job tabs with an inspector, a live log, a command palette,
//! menus, dialogs, toasts and settings.

mod activity;
mod chrome;
mod data;
mod feed;
mod inspector;
mod jobs;
mod new_job;
mod overview;
mod settings;
#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::time::Duration;

use iced::keyboard::key::Named;
use iced::time::Instant;
use iced::widget::{Text, column, container, responsive, row, sensor, space, text};
use iced::{Element, Length, Size, Subscription, Task, Theme};
use iced_cube::context_menu;
use iced_cube::data::data_table;
use iced_cube::data::json_viewer::{self, NodeId};
use iced_cube::data::log_viewer::{self, Level, LineId};
use iced_cube::data::property_grid;
use iced_cube::dropdown_menu::{self, Output as MenuOutput};
use iced_cube::feedback::alert::Variant as AlertVariant;
use iced_cube::feedback::spinner::advance;
use iced_cube::forms::combobox;
use iced_cube::keys::{self, Chord, Keymap};
use iced_cube::layout::accordion;
use iced_cube::navigation::command;
use iced_cube::navigation::document_tabs;
use iced_cube::navigation::tabs::{self, tab};
use iced_cube::overlay::dialog;
use iced_cube::overlay::popover;
use iced_cube::overlay::toast::{self, Variant as ToastVariant, toast, toasts};
use iced_cube::primitives::toggle_group;
use iced_cube::theme::{self, Tokens, text_size};
use iced_cube::{alert, separator, vertical_separator};

use crate::app::ThemeChoice;
use crate::bridge;
use data::{Environment, Job, JobId, Queue, Range, Runbook, Schedule, Status, TEMPLATES};
use feed::{Update, Worker};
use inspector::{Doc, Field, Inspector, Pane};
use new_job::Draft;
use settings::Settings;

/// Below this width secondary panels collapse and rows stack.
const NARROW: f32 = 640.0;
/// From this width the sidebar shows beside the page.
const WIDE: f32 = 1100.0;
const SIDEBAR: f32 = 248.0;
const LOG_LIMIT: usize = 2000;
const JOB_LIMIT: usize = 16;
/// Rows per page in the job list. The first holds every job at once.
const PAGE_SIZES: [usize; 3] = [20, 10, 5];
const QUEUE_LIMIT: usize = 4;
/// Jobs that had finished before the demo started, for the Succeeded total.
const EARLIER_SUCCESSES: usize = 214;
const RUNBOOKS: [Runbook; 3] = [Runbook::Degraded, Runbook::Retry, Runbook::Escalation];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Overview,
    Jobs,
    Activity,
    Settings,
}

impl Page {
    const ALL: [Page; 4] = [Page::Overview, Page::Jobs, Page::Activity, Page::Settings];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeMode {
    /// Follows the host: the docs site's toggle or the desktop default.
    System,
    Light,
    Dark,
}

/// Items of the toolbar's "More" menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuItem {
    Sidebar,
    Compact,
    System,
    Light,
    Dark,
    Environment,
    Production,
    Staging,
    Development,
    Export,
    SignOut,
}

/// Items of a job row's context menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowAction {
    Open,
    Logs,
    Retry,
    Pause,
    Resume,
    Queue,
    High,
    Normal,
    Low,
    CopyId,
    Delete,
}

/// What the command palette and the sidebar finder can do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cmd {
    Go(Page),
    FailedJobs,
    RunningJobs,
    MyJobs,
    NewJob,
    RetryFailed,
    ToggleScheduler,
    ClearFinished,
    ToggleTheme,
    ToggleSidebar,
    ClearToasts,
    Shortcuts,
    Open(JobId),
}

/// A destructive action waiting for confirmation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pending {
    Delete(JobId),
    DeleteSelected,
    ClearFinished,
}

/// A deleted job and its position in the list, so Undo can put it back.
pub type Placed = (usize, Job);

#[derive(Debug, Clone)]
pub enum Message {
    Tabs(tabs::Event<Page>),
    Range(tabs::Event<Range>),
    Menu(dropdown_menu::Event<MenuItem>),
    ToggleHelp,
    CloseHelp,
    OpenPalette,
    ClosePalette,
    Palette(command::Event<Cmd>),
    Finder(command::Event<Cmd>),
    CloseDrawer,
    Run(Cmd),
    OpenNewJob,
    CloseNewJob,
    Draft(new_job::Message),
    CreateJob,
    Table(data_table::Event<JobId>),
    RowMenu(context_menu::Event<RowAction, JobId>),
    ListHover(bool),
    ShowNew,
    PauseSelected,
    DeleteSelected,
    Confirm,
    Cancel,
    OpenJob(JobId),
    ViewLogs(JobId),
    Documents(document_tabs::Event<Doc>),
    Inspector(JobId, property_grid::Event<Field>),
    GridMenu(context_menu::Event<property_grid::MenuItem, Field>),
    Json(JobId, json_viewer::Event),
    JsonMenu(context_menu::Event<json_viewer::MenuItem, NodeId>),
    Pane(toggle_group::Event<Pane>),
    Logs(log_viewer::Event),
    LogMenu(context_menu::Event<log_viewer::MenuItem, LineId>),
    Runbooks(accordion::Event<Runbook>),
    Settings(settings::Message),
    Refresh,
    Feed(feed::Event),
    Submit,
    Toast(toast::Event),
    Restore(Vec<Placed>),
    Tick(Instant),
    Key(keys::Event),
    Resized(Size),
    Host(bridge::Event),
}

/// Every keymap the app routes, one per component, with the demo's changes.
#[derive(Debug, Clone)]
struct Keymaps {
    tabs: Keymap<tabs::Action>,
    /// The page tabs while the job tabs are on screen, which own Ctrl+Tab
    /// and Ctrl+Shift+Tab then. The arrow keys still switch pages.
    tabs_beside_documents: Keymap<tabs::Action>,
    /// Switches pages from anywhere while no job tabs are on screen.
    tabs_anywhere: Keymap<tabs::Action>,
    documents: Keymap<document_tabs::Action>,
    accordion: Keymap<accordion::Action>,
    menu: Keymap<dropdown_menu::Action>,
    row_menu: Keymap<context_menu::Action>,
    help: Keymap<popover::Action>,
    toast: Keymap<toast::Action>,
    command: Keymap<command::Action>,
    combobox: Keymap<combobox::Action>,
    dialog: Keymap<dialog::Action>,
    table: Keymap<data_table::Action>,
    log: Keymap<log_viewer::Action>,
    grid: Keymap<property_grid::Action>,
    json: Keymap<json_viewer::Action>,
    settings: settings::Keys,
}

impl Default for Keymaps {
    fn default() -> Self {
        let tabs = tabs::default_keymap();
        let tabs_beside_documents = tabs
            .clone()
            .unbind(&Chord::named(Named::Tab).ctrl())
            .unbind(&Chord::named(Named::Tab).ctrl().shift());
        Self {
            tabs,
            tabs_beside_documents,
            tabs_anywhere: tabs::app_keymap(),
            // Browsers keep Ctrl+Tab and Ctrl+W for their own tabs, so the
            // web demo also switches with Ctrl+[ and Ctrl+]. New jobs come
            // from the header, so Ctrl+N stays free.
            documents: document_tabs::default_keymap()
                .unbind_action(&document_tabs::Action::New)
                .bind(Chord::character(']').ctrl(), document_tabs::Action::Next)
                .bind(
                    Chord::character('[').ctrl(),
                    document_tabs::Action::Previous,
                ),
            accordion: accordion::app_keymap(),
            // F10 opens the menu, as it opens a menu bar on the desktop.
            menu: dropdown_menu::default_keymap()
                .bind(Chord::named(Named::F10), dropdown_menu::Action::Open),
            row_menu: context_menu::default_keymap(),
            help: popover::default_keymap()
                .bind(Chord::character('/').command(), popover::Action::Toggle),
            toast: toast::default_keymap(),
            command: command::default_keymap(),
            combobox: combobox::default_keymap(),
            dialog: dialog::default_keymap(),
            table: data_table::default_keymap(),
            log: log_viewer::default_keymap(),
            grid: property_grid::default_keymap(),
            json: json_viewer::default_keymap(),
            settings: settings::Keys::default(),
        }
    }
}

/// Opens the command palette from anywhere, and closes it again.
fn palette_chord() -> Chord {
    Chord::character('k').command()
}

/// Searches whatever the page shows, when nothing focused took it first.
fn search_chord() -> Chord {
    Chord::character('f').command()
}

#[derive(Debug)]
pub struct Example {
    page: tabs::State<Page>,
    range: tabs::State<Range>,
    menu: dropdown_menu::State<MenuItem>,
    theme: ThemeMode,
    environment: Environment,
    /// The window width, for choices made in `update`.
    width: f32,
    sidebar: bool,
    /// The sidebar as a dialog, on windows too narrow to show it beside the page.
    drawer: bool,
    compact: bool,
    help: bool,
    palette_open: bool,
    palette: command::State<Cmd>,
    finder: command::State<Cmd>,
    new_job_open: bool,
    draft: Draft,
    pending: Option<Pending>,
    jobs: Vec<Job>,
    next_id: u32,
    next_template: usize,
    succeeded: usize,
    /// The job list: a copy of the jobs on show, with its search, filters,
    /// sort, ticked rows and column widths. `sync_table` keeps it up to date.
    table: data_table::State<Job, JobId>,
    row_menu: context_menu::State<RowAction, JobId>,
    list_hovered: bool,
    /// Submitted jobs held back behind the "new jobs" pill.
    fresh: Vec<JobId>,
    /// The job list and the jobs opened beside it.
    documents: document_tabs::State<Doc>,
    inspectors: HashMap<JobId, Inspector>,
    grid_menu: context_menu::State<property_grid::MenuItem, Field>,
    json_menu: context_menu::State<json_viewer::MenuItem, NodeId>,
    panes: toggle_group::State<Pane>,
    logs: log_viewer::State,
    log_sender: Option<log_viewer::Sender>,
    log_menu: context_menu::State<log_viewer::MenuItem, LineId>,
    /// When the demo started, for its clock.
    epoch: Instant,
    runbooks: accordion::State<Runbook>,
    settings: Settings,
    // Undo toasts carry the message that restores what they report.
    toasts: toast::State<Message>,
    toast_sender: Option<toast::Sender>,
    feed: Option<feed::Sender>,
    phase: f32,
    last_tick: Option<Instant>,
    keys: Keymaps,
}

impl Default for Example {
    fn default() -> Self {
        let jobs = data::jobs();
        let next_id = jobs.iter().map(|job| job.id.0).max().unwrap_or(1000) + 1;
        let succeeded = EARLIER_SUCCESSES
            + jobs
                .iter()
                .filter(|job| job.status == Status::Succeeded)
                .count();
        let table = data_table::State::new(jobs::columns(), jobs.clone(), |job: &Job| job.id)
            .with_selection(true)
            .with_page_sizes(PAGE_SIZES);
        let mut logs = log_viewer::State::new().with_limit(LOG_LIMIT);
        logs.extend(data::logs());
        Self {
            page: tabs::State::new([
                tab(Page::Overview, "Overview"),
                tab(Page::Jobs, "Jobs"),
                tab(Page::Activity, "Activity"),
                tab(Page::Settings, "Settings"),
            ]),
            range: tabs::State::new([
                tab(Range::Day, "24h"),
                tab(Range::Week, "7d"),
                tab(Range::Month, "30d"),
            ]),
            menu: dropdown_menu::State::new(chrome::menu_entries()),
            theme: ThemeMode::System,
            environment: Environment::Production,
            width: WIDE,
            sidebar: true,
            drawer: false,
            compact: false,
            help: false,
            palette_open: false,
            palette: command::State::new([]),
            finder: chrome::finder(),
            new_job_open: false,
            draft: Draft::default(),
            pending: None,
            jobs,
            next_id,
            next_template: 0,
            succeeded,
            table,
            row_menu: context_menu::State::new(jobs::row_menu_entries()),
            list_hovered: false,
            fresh: Vec::new(),
            documents: inspector::documents(),
            inspectors: HashMap::new(),
            grid_menu: property_grid::menu(),
            json_menu: json_viewer::menu(),
            panes: inspector::panes(),
            logs,
            log_sender: None,
            log_menu: log_viewer::menu(),
            epoch: Instant::now(),
            runbooks: accordion::State::new(accordion::Mode::Single).with_open(Runbook::Degraded),
            settings: Settings::default(),
            toasts: toast::State::default(),
            toast_sender: None,
            feed: None,
            phase: 0.15,
            last_tick: None,
            keys: Keymaps::default(),
        }
    }
}

impl Example {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        let task = self.handle(message);
        self.sync_documents();
        self.settle_list();
        self.sync_table();
        task
    }

    fn handle(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Tabs(event) => {
                let _ = self.page.update(event);
            }
            Message::Range(event) => {
                let _ = self.range.update(event);
            }
            Message::Menu(event) => self.menu_event(event),
            Message::ToggleHelp => self.help = !self.help,
            Message::CloseHelp => self.help = false,
            Message::OpenPalette => self.open_palette(),
            Message::ClosePalette => self.palette_open = false,
            Message::Palette(event) => match self.palette.update(event) {
                Some(command::Output::Activated(cmd)) => {
                    self.palette_open = false;
                    self.run(cmd);
                }
                Some(command::Output::Closed) => self.palette_open = false,
                _ => {}
            },
            Message::Finder(event) => {
                if let Some(command::Output::Activated(cmd)) = self.finder.update(event) {
                    self.drawer = false;
                    self.run(cmd);
                }
            }
            Message::CloseDrawer => self.drawer = false,
            Message::Run(cmd) => self.run(cmd),
            Message::OpenNewJob => {
                self.draft = Draft::default();
                self.new_job_open = true;
            }
            Message::CloseNewJob => self.new_job_open = false,
            Message::Draft(message) => self.draft.update(message),
            Message::CreateJob => self.create_job(),
            Message::Table(event) => self.table_event(event),
            Message::RowMenu(event) => return self.row_menu_event(event),
            Message::ListHover(hovered) => self.list_hovered = hovered,
            Message::ShowNew => self.show_new(),
            Message::PauseSelected => self.pause_selected(),
            Message::DeleteSelected => self.pending = Some(Pending::DeleteSelected),
            Message::Confirm => self.confirm(),
            Message::Cancel => self.pending = None,
            Message::OpenJob(id) => self.open_job(id),
            Message::ViewLogs(id) => return self.row_action(id, RowAction::Logs),
            Message::Documents(event) => self.documents_event(event),
            Message::Inspector(id, event) => return self.inspector_event(id, event),
            Message::GridMenu(event) => return self.grid_menu_event(event),
            Message::Json(id, event) => return self.json_event(id, event),
            Message::JsonMenu(event) => return self.json_menu_event(event),
            Message::Pane(event) => {
                let _ = self.panes.update(event);
            }
            Message::Logs(event) => return self.logs_event(event),
            Message::LogMenu(event) => return self.log_menu_event(event),
            Message::Runbooks(event) => {
                let _ = self.runbooks.update(event);
            }
            Message::Settings(settings::Message::ClearFinished) => {
                self.pending = Some(Pending::ClearFinished);
            }
            Message::Settings(message) => {
                if self.settings.update(message) {
                    let workspace = &self.settings.applied().workspace;
                    let description = format!("Everyone in {workspace} sees the new settings.");
                    self.notify(
                        toast("Settings saved")
                            .description(description)
                            .variant(ToastVariant::Success),
                    );
                    self.schedule();
                }
            }
            Message::Refresh => {
                self.log(Level::Info, "scheduler", "Manual refresh requested");
                self.notify(toast("Refreshed").description("Job states are up to date."));
            }
            Message::Feed(feed::Event::Ready(sender)) => self.feed = Some(sender),
            Message::Feed(feed::Event::Received(updates)) => {
                for update in updates {
                    self.apply(update);
                }
                self.schedule();
            }
            Message::Submit => {
                let template = self.next_template;
                self.next_template = (template + 1) % TEMPLATES.len();
                self.apply(Update::Submitted(template));
                self.schedule();
            }
            Message::Toast(event) => return self.toast_event(event),
            Message::Restore(jobs) => self.restore(jobs),
            Message::Tick(now) => {
                if let Some(last) = self.last_tick {
                    self.phase = advance(self.phase, now - last);
                }
                self.last_tick = Some(now);
            }
            Message::Key(key) => return self.key(&key),
            Message::Resized(size) => {
                self.width = size.width;
                if self.width >= WIDE {
                    self.drawer = false;
                }
            }
            // The page's own toggle wins: the app follows the host again.
            Message::Host(bridge::Event::Theme(_)) => self.apply_theme(ThemeMode::System),
            // The gallery around the demo tells the page, which moves focus on.
            Message::Host(bridge::Event::Tab { .. } | bridge::Event::Ping(_)) => {}
        }
        Task::none()
    }

    pub fn view(&self) -> Element<'_, Message> {
        let app = responsive(move |size| {
            let narrow = size.width < NARROW;
            self.dialogs(self.shell(size), narrow)
        });
        let app = sensor(app)
            .on_show(Message::Resized)
            .on_resize(Message::Resized);

        toasts(&self.toasts, app).on_event(Message::Toast).into()
    }

    pub fn subscription(&self) -> Subscription<Message> {
        let worker = match self.worker() {
            Some(worker) => Subscription::run_with(worker, Worker::run).map(|never| match never {}),
            None => Subscription::none(),
        };
        // Spinners only animate while a job runs or the log streams.
        let streaming = self.page.selected() == Some(Page::Activity) && !self.logs.is_paused();
        let ticks = if self.jobs.iter().any(|job| job.status == Status::Running) || streaming {
            feed::ticks(Duration::from_millis(40)).map(Message::Tick)
        } else {
            Subscription::none()
        };
        // Releasing Ctrl ends a walk through recently used job tabs.
        let cycle_end = if self.documents_shown() {
            document_tabs::cycle_end().map(|end| Message::Documents(end.into()))
        } else {
            Subscription::none()
        };

        Subscription::batch([
            keys::subscription().map(Message::Key),
            bridge::subscription().map(Message::Host),
            feed::subscription().map(Message::Feed),
            log_viewer::subscription().map(Message::Logs),
            cycle_end,
            feed::ticks(feed::SUBMIT_EVERY).map(|_| Message::Submit),
            toast::subscription().map(Message::Toast),
            toast::timer(&self.toasts).map(Message::Toast),
            worker,
            ticks,
        ])
    }

    /// The demo's own theme, or `None` to follow the host.
    pub fn theme(&self) -> Option<Theme> {
        match self.theme {
            ThemeMode::System => None,
            ThemeMode::Light => Some(theme::light()),
            ThemeMode::Dark => Some(theme::dark()),
        }
    }

    /// The header, the sidebar on wide windows, the banner, the tabs and the
    /// open page.
    fn shell(&self, size: Size) -> Element<'_, Message> {
        let narrow = size.width < NARROW;
        let sidebar = self.sidebar && size.width >= WIDE;
        let gutter = gutter(size.width);
        let content = self.content_width(size.width);

        let selected = self.page.selected().unwrap_or(Page::Overview);
        // Card pages keep their gutters inside the scroll area for their shadows.
        let card_page = matches!(selected, Page::Overview | Page::Settings);
        let page = match selected {
            Page::Overview => self.overview(content, gutter),
            Page::Jobs => self.jobs_page(narrow, content),
            Page::Activity => self.activity(),
            Page::Settings => self.settings_page(narrow, gutter),
        };
        // Each page has a slot of its own, and the others hold empty space, so
        // no page inherits another's widget state, such as a scroll position.
        let mut page = Some(page);
        let page = column(
            Page::ALL.map(|slot| match page.take_if(|_| slot == selected) {
                Some(page) => page,
                None => space().into(),
            }),
        )
        .height(Length::Fill);

        let mut main = column![].width(Length::Fill).height(Length::Fill);
        let banner = self.settings.applied().banner.trim();
        if !banner.is_empty() {
            main = main.push(
                container(
                    alert(banner)
                        .variant(AlertVariant::Warning)
                        .width(Length::Fill),
                )
                .padding(iced::Padding {
                    top: 12.0,
                    right: gutter,
                    bottom: 0.0,
                    left: gutter,
                }),
            );
        }
        let main = main
            .push(
                container(
                    tabs::tabs(&self.page)
                        .width(Length::Fill)
                        .keymap(self.page_keymap().clone())
                        .on_event(Message::Tabs),
                )
                .padding(iced::Padding {
                    top: 12.0,
                    right: gutter,
                    bottom: if card_page { 0.0 } else { 12.0 },
                    left: gutter,
                }),
            )
            .push(
                container(page)
                    .padding(iced::Padding {
                        top: if card_page { 0.0 } else { 4.0 },
                        right: if card_page { 0.0 } else { gutter },
                        bottom: 0.0,
                        left: if card_page { 0.0 } else { gutter },
                    })
                    .width(Length::Fill)
                    .height(Length::Fill),
            );

        let body: Element<'_, Message> = if sidebar {
            row![self.sidebar_view(), vertical_separator(), main].into()
        } else {
            main.into()
        };

        column![self.header(narrow, gutter), separator(), body]
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    /// The width a page gets in a window `width` wide.
    fn content_width(&self, width: f32) -> f32 {
        let sidebar = if self.sidebar && width >= WIDE {
            SIDEBAR + 1.0
        } else {
            0.0
        };
        width - 2.0 * gutter(width) - sidebar
    }

    fn settings_page(&self, narrow: bool, gutter: f32) -> Element<'_, Message> {
        iced_cube::scroll_area(
            container(
                self.settings
                    .view(&self.keys.settings, narrow)
                    .map(Message::Settings),
            )
            .padding(iced::Padding {
                top: 16.0,
                bottom: gutter,
                right: gutter + if narrow { 0.0 } else { 12.0 },
                left: gutter,
            })
            .width(Length::Fill),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    }

    /// Keys no focused widget or open overlay used. Each layer takes what
    /// it needs and passes the rest on: dialogs, the palette chord, the
    /// menus, toasts, the open page, and last the page tabs.
    fn key(&mut self, key: &keys::Event) -> Task<Message> {
        let toggles_palette = palette_chord().matches(&key.key, key.modifiers);
        // An open dialog keeps every key except the ones it passes through.
        if self.palette_open || self.new_job_open || self.pending.is_some() || self.drawer {
            if toggles_palette && self.palette_open {
                self.palette_open = false;
            }
            return Task::none();
        }
        if toggles_palette {
            self.open_palette();
            return Task::none();
        }
        // Open menus and popovers have already taken their keys, so only
        // the chords that open them arrive here.
        if let Some(event) = self.menu.key_event(&self.keys.menu, key) {
            self.menu_event(event);
            return Task::none();
        }
        if let Some(open) = self
            .keys
            .help
            .resolve_event(key)
            .and_then(|action| action.apply(self.help))
        {
            self.help = open;
            return Task::none();
        }
        if !self.toasts.is_empty()
            && let Some(action) = self.keys.toast.resolve_event(key)
        {
            return self.toast_events(action.events(&self.toasts));
        }

        let handled = match self.page.selected() {
            Some(Page::Overview) => self.overview_key(key).then(Task::none),
            Some(Page::Jobs) => self.jobs_key(key),
            Some(Page::Activity) => self.activity_key(key),
            Some(Page::Settings) => self
                .settings
                .key(&self.keys.settings, key)
                .map(|message| self.handle(Message::Settings(message))),
            None => None,
        };
        if let Some(task) = handled {
            return task;
        }
        // The page tab list resolves its arrow keys itself while focused;
        // from anywhere else only Ctrl+Tab switches pages, and not while the
        // job tabs own it.
        if !self.documents_shown()
            && let Some(event) = self.page.key_event(&self.keys.tabs_anywhere, key)
        {
            let _ = self.page.update(event);
        }
        Task::none()
    }

    /// The page tabs' keymap, which gives up Ctrl+Tab and Ctrl+Shift+Tab
    /// while the job tabs are on screen, so only one of them owns a chord.
    fn page_keymap(&self) -> &Keymap<tabs::Action> {
        if self.documents_shown() {
            &self.keys.tabs_beside_documents
        } else {
            &self.keys.tabs
        }
    }

    /// The runbook headers resolve Up and Down themselves while pressed or
    /// focused; from anywhere else only the expand and collapse chords act.
    fn overview_key(&mut self, key: &keys::Event) -> bool {
        let events = self
            .runbooks
            .key_events(&self.keys.accordion, &RUNBOOKS, key);
        let handled = !events.is_empty();
        for event in events {
            let _ = self.runbooks.update(event);
        }
        handled
    }

    /// The job tabs first, then search, then the list while it shows.
    fn jobs_key(&mut self, key: &keys::Event) -> Option<Task<Message>> {
        if self.documents_key(key) {
            return Some(Task::none());
        }
        if search_chord().matches(&key.key, key.modifiers) {
            return Some(self.focus_job_search());
        }
        // An open job's inspector and JSON resolve their keys while focused.
        if self.active_job().is_some() {
            return None;
        }

        if let Some(id) = self.cursor() {
            if let Some(event) = self.row_menu.key_event(&self.keys.row_menu, key, id) {
                return Some(self.row_menu_event(event));
            }
            if Chord::named(Named::Delete).matches(&key.key, key.modifiers) {
                self.pending = Some(Pending::Delete(id));
                return Some(Task::none());
            }
        }

        // The table resolves these itself while it has focus. Here they
        // drive it from anywhere on the page, and its ring shows where.
        let event = self.table.key_event(&self.keys.table, key)?;
        self.table_event(event);
        let _ = self.table.update(data_table::Event::Focus(true));
        Some(Task::none())
    }

    /// The row the keyboard acts on in the job list.
    fn cursor(&self) -> Option<JobId> {
        self.table.highlighted().copied()
    }

    /// Moves the keyboard to a job's row, which may have only just joined
    /// the list.
    fn point_at(&mut self, id: JobId) {
        self.sync_table();
        // The row may be on another page. A filter may hide it, and then
        // nothing is pointed at.
        if let Some(position) = self.shown().iter().position(|shown| *shown == id) {
            let page = position / self.table.page_size();
            let _ = self.table.update(data_table::Event::Page(page));
        }
        let _ = self.table.update(data_table::Event::Press(id));
    }

    fn table_event(&mut self, event: data_table::Event<JobId>) {
        use data_table::Event;

        let filtered = matches!(
            event,
            Event::Search(_) | Event::Filter(..) | Event::ClearFilters
        );
        // Phones have no double click, so a tap opens the job.
        let tapped = match event {
            Event::Press(id) if self.width < NARROW => Some(id),
            _ => None,
        };
        let output = self.table.update(event);
        if filtered {
            self.untick_hidden();
        }
        if let Some(data_table::Output::Activated(id)) = output {
            self.open_job(id);
        }
        if let Some(id) = tapped {
            self.open_job(id);
        }
    }

    /// Brings the table's rows up to date with the jobs, leaving out new
    /// jobs held behind the pill.
    fn sync_table(&mut self) {
        let rows: Vec<Job> = self
            .jobs
            .iter()
            .filter(|job| !self.fresh.contains(&job.id))
            .cloned()
            .collect();
        self.table.set_rows(rows);

        // A row can leave under its own menu, when its job no longer
        // passes a filter. The menu goes with it.
        let orphaned = self.row_menu.is_open()
            && self
                .row_menu
                .target()
                .is_some_and(|target| !self.shown().contains(target));
        if orphaned {
            let close = context_menu::Event::Menu(dropdown_menu::Event::Close);
            let _ = self.row_menu.update(close);
        }
    }

    fn menu_event(&mut self, event: dropdown_menu::Event<MenuItem>) {
        match self.menu.update(event) {
            Some(MenuOutput::Toggled(MenuItem::Sidebar, on)) => self.toggle_sidebar(on),
            Some(MenuOutput::Toggled(MenuItem::Compact, on)) => self.compact = on,
            Some(MenuOutput::Selected(item)) => self.menu_selected(item),
            Some(MenuOutput::Activated(MenuItem::Export)) => self.notify(
                toast("Export ready")
                    .description(format!("fernhill-jobs.csv has {} rows.", self.jobs.len())),
            ),
            Some(MenuOutput::Activated(MenuItem::SignOut)) => self.notify(
                toast("You are still signed in")
                    .description("Signing out is switched off in the demo."),
            ),
            _ => {}
        }
    }

    /// Shows or hides the sidebar, or opens it as a dialog when the window
    /// is too narrow to show it beside the page.
    fn toggle_sidebar(&mut self, on: bool) {
        if self.width < WIDE {
            self.drawer = true;
        } else {
            self.sidebar = on;
        }
        self.menu.set_checked(MenuItem::Sidebar, self.sidebar);
    }

    fn menu_selected(&mut self, item: MenuItem) {
        let environment = match item {
            MenuItem::System => return self.set_theme(ThemeMode::System),
            MenuItem::Light => return self.set_theme(ThemeMode::Light),
            MenuItem::Dark => return self.set_theme(ThemeMode::Dark),
            MenuItem::Production => Environment::Production,
            MenuItem::Staging => Environment::Staging,
            MenuItem::Development => Environment::Development,
            _ => return,
        };
        self.environment = environment;
        self.notify(toast(format!("Switched to {}", environment.label())));
    }

    /// A theme picked in the app, which the hosting page follows.
    fn set_theme(&mut self, mode: ThemeMode) {
        self.apply_theme(mode);
        bridge::report_theme(match mode {
            ThemeMode::System => None,
            ThemeMode::Light => Some(ThemeChoice::Light),
            ThemeMode::Dark => Some(ThemeChoice::Dark),
        });
    }

    fn apply_theme(&mut self, mode: ThemeMode) {
        self.theme = mode;
        for (item, candidate) in [
            (MenuItem::System, ThemeMode::System),
            (MenuItem::Light, ThemeMode::Light),
            (MenuItem::Dark, ThemeMode::Dark),
        ] {
            self.menu.set_checked(item, candidate == mode);
        }
    }

    fn open_palette(&mut self) {
        self.palette = self.palette_state();
        self.palette_open = true;
        self.help = false;
    }

    /// Runs a palette or finder command. Most of them say what they did with a toast.
    fn run(&mut self, cmd: Cmd) {
        match cmd {
            Cmd::Go(page) => self.go(page),
            Cmd::FailedJobs => self.show_jobs(jobs::STATUS, Status::Failed.label()),
            Cmd::RunningJobs => self.show_jobs(jobs::STATUS, Status::Running.label()),
            Cmd::MyJobs => self.show_jobs(jobs::OWNER, data::ME),
            Cmd::NewJob => {
                let _ = self.handle(Message::OpenNewJob);
            }
            Cmd::RetryFailed => {
                let retried = self
                    .jobs
                    .iter_mut()
                    .filter(|job| job.status == Status::Failed)
                    .fold(0, |n, job| {
                        retry(job);
                        n + 1
                    });
                self.notify(toast(format!("Retrying {}", count(retried, "failed job"))));
                self.schedule();
            }
            Cmd::ToggleScheduler => {
                let on = !self.settings.applied().scheduler;
                self.settings.set_scheduler(on);
                let state = if on { "resumed" } else { "paused" };
                self.notify(toast(format!("Scheduler {state}")));
                self.schedule();
            }
            Cmd::ClearFinished => self.pending = Some(Pending::ClearFinished),
            Cmd::ToggleTheme => self.set_theme(match self.theme {
                ThemeMode::Dark => ThemeMode::Light,
                ThemeMode::System | ThemeMode::Light => ThemeMode::Dark,
            }),
            Cmd::ToggleSidebar => self.toggle_sidebar(!self.sidebar),
            Cmd::ClearToasts => {
                let _ = self.toast_events(toast::Action::DismissAll.events(&self.toasts));
            }
            Cmd::Shortcuts => self.help = true,
            Cmd::Open(id) => self.open_job(id),
        }
    }

    fn go(&mut self, page: Page) {
        let _ = self.page.update(tabs::Event::Select(page));
    }

    /// Shows the job list filtered to one value of one column.
    fn show_jobs(&mut self, column: data_table::ColumnId, value: &str) {
        self.table_event(data_table::Event::ClearFilters);
        self.table_event(data_table::Event::Filter(column, Some(value.to_owned())));
        self.go(Page::Jobs);
    }

    fn create_job(&mut self) {
        let Some(submission) = self.draft.submit() else {
            return;
        };
        let id = JobId(self.next_id);
        self.next_id += 1;
        let mut job = Job::new(id, submission.name, data::ME, submission.source);
        job.queue = submission.queue;
        job.schedule = submission.schedule;
        job.notes = submission.notes;
        job.status = if submission.schedule != Schedule::Once {
            Status::Scheduled
        } else if submission.start_now {
            Status::Queued
        } else {
            Status::Paused
        };
        let region = self.settings.applied().region;
        self.notify(
            toast(format!("Created {}", job.name))
                .description(format!("{id}, {}, runs in {region}", submission.schedule))
                .variant(ToastVariant::Success),
        );
        self.jobs.insert(0, job);
        self.new_job_open = false;
        self.point_at(id);
        self.schedule();
    }

    fn row_menu_event(&mut self, event: context_menu::Event<RowAction, JobId>) -> Task<Message> {
        if let context_menu::Event::Open(id, _) | context_menu::Event::OpenFromKeyboard(id) = event
        {
            self.point_at(id);
            self.prepare_row_menu(id);
        }
        let output = self.row_menu.update(event);
        let Some(&target) = self.row_menu.target() else {
            return Task::none();
        };
        match output {
            Some(MenuOutput::Activated(action)) => return self.row_action(target, action),
            Some(MenuOutput::Selected(action)) => {
                let queue = match action {
                    RowAction::High => Queue::High,
                    RowAction::Low => Queue::Low,
                    _ => Queue::Normal,
                };
                if let Some(job) = self.job_mut(target) {
                    job.queue = queue;
                }
            }
            _ => {}
        }
        Task::none()
    }

    /// Enables the actions that make sense for the job's status.
    fn prepare_row_menu(&mut self, id: JobId) {
        let Some(job) = self.job(id) else {
            return;
        };
        let (status, queue) = (job.status, job.queue);
        self.row_menu
            .set_disabled(RowAction::Retry, status != Status::Failed);
        self.row_menu
            .set_disabled(RowAction::Pause, status != Status::Running);
        self.row_menu
            .set_disabled(RowAction::Resume, status != Status::Paused);
        for (action, candidate) in [
            (RowAction::High, Queue::High),
            (RowAction::Normal, Queue::Normal),
            (RowAction::Low, Queue::Low),
        ] {
            self.row_menu.set_checked(action, candidate == queue);
        }
    }

    fn row_action(&mut self, id: JobId, action: RowAction) -> Task<Message> {
        let Some(job) = self.job_mut(id) else {
            return Task::none();
        };
        match action {
            RowAction::Open => self.open_job(id),
            RowAction::Logs => {
                let name = job.name.clone();
                self.go(Page::Activity);
                return self.logs_event(log_viewer::Event::Search(name));
            }
            RowAction::Retry => {
                retry(job);
                self.schedule();
            }
            RowAction::Pause => job.status = Status::Paused,
            RowAction::Resume => {
                job.status = Status::Queued;
                self.schedule();
            }
            RowAction::CopyId => {
                let message = format!("Copied {id}");
                self.notify(toast(message).description("Paste it into a ticket or a query."));
                return bridge::copy(id.to_string());
            }
            RowAction::Delete => self.pending = Some(Pending::Delete(id)),
            RowAction::Queue | RowAction::High | RowAction::Normal | RowAction::Low => {}
        }
        Task::none()
    }

    fn pause_selected(&mut self) {
        let selected = self.selected();
        let mut paused = 0;
        for job in self
            .jobs
            .iter_mut()
            .filter(|job| selected.contains(&job.id))
        {
            if job.status == Status::Running {
                job.status = Status::Paused;
                paused += 1;
            }
        }
        let _ = self.table.update(data_table::Event::ClearSelection);
        self.notify(toast(format!("Paused {}", count(paused, "job"))));
        self.schedule();
    }

    fn confirm(&mut self) {
        let Some(pending) = self.pending.take() else {
            return;
        };
        let selected = self.selected();
        // Each removed job keeps its place in the list so Undo can put it back.
        let (removed, kept): (Vec<Placed>, Vec<Placed>) = std::mem::take(&mut self.jobs)
            .into_iter()
            .enumerate()
            .partition(|(_, job)| match pending {
                Pending::Delete(id) => job.id == id,
                Pending::DeleteSelected => selected.contains(&job.id),
                Pending::ClearFinished => job.status.is_finished(),
            });
        self.jobs = kept.into_iter().map(|(_, job)| job).collect();
        if removed.is_empty() {
            return;
        }

        let title = match removed.as_slice() {
            [(_, job)] => format!("Deleted {} ({})", job.name, job.id),
            jobs => format!("Deleted {}", count(jobs.len(), "job")),
        };
        let retention = self.settings.applied().retention;
        let _ = self.toasts.push_with(
            toast(title)
                .description(format!("Logs are kept for {retention} days."))
                .action("Undo"),
            Message::Restore(removed),
        );
        self.schedule();
    }

    /// Puts deleted jobs back where they were, earliest position first.
    fn restore(&mut self, jobs: Vec<Placed>) {
        let title = match jobs.as_slice() {
            [(_, job)] => format!("Restored {}", job.name),
            jobs => format!("Restored {}", count(jobs.len(), "job")),
        };
        for (index, job) in jobs {
            let index = index.min(self.jobs.len());
            self.jobs.insert(index, job);
        }
        self.notify(toast(title));
        self.schedule();
    }

    fn toast_event(&mut self, event: toast::Event) -> Task<Message> {
        let event = match event {
            toast::Event::Received(batch) => toast::Event::Received(self.allowed(batch)),
            event => event,
        };
        match self.toasts.update(event) {
            Some(toast::Output::Ready(sender)) => self.toast_sender = Some(sender),
            Some(toast::Output::Payload(message)) => return self.handle(message),
            Some(toast::Output::Action(..)) | None => {}
        }
        Task::none()
    }

    fn toast_events(&mut self, events: Vec<toast::Event>) -> Task<Message> {
        Task::batch(events.into_iter().map(|event| self.toast_event(event)))
    }

    /// Worker toasts that the notification settings let through.
    fn allowed(&self, batch: Vec<toast::Toast>) -> Vec<toast::Toast> {
        let settings = self.settings.applied();
        if !settings.toasts {
            return Vec::new();
        }
        batch
            .into_iter()
            .filter(|toast| !settings.failures_only || toast.variant == ToastVariant::Destructive)
            .collect()
    }

    fn notify(&mut self, toast: toast::Toast) {
        let _ = self.toasts.push(toast);
    }

    fn apply(&mut self, update: Update) {
        match update {
            Update::Progress(id, progress) => {
                if let Some(job) = self.job_mut(id).filter(|job| job.status == Status::Running) {
                    job.progress = progress;
                }
            }
            Update::Succeeded(id) => {
                let Some(job) = self.job_mut(id) else {
                    return;
                };
                if job.status == Status::Succeeded {
                    return;
                }
                job.status = Status::Succeeded;
                job.progress = 1.0;
                self.succeeded += 1;
            }
            Update::Failed(id, progress) => self.failed(id, progress),
            Update::Submitted(template) => self.submitted(template),
        }
    }

    /// Starts a failed job again while it has retries left, and otherwise
    /// marks it failed and tells the owner.
    fn failed(&mut self, id: JobId, progress: f32) {
        let settings = self.settings.applied();
        let (workspace_retries, channel) = (settings.retries, settings.channel);
        let Some(job) = self.job_mut(id) else {
            return;
        };
        let retries = job.retries.unwrap_or(workspace_retries);
        if job.attempts < retries {
            job.attempts += 1;
            job.status = Status::Queued;
            job.progress = 0.0;
            let line = format!(
                "{} ({id}) retrying, attempt {} of {retries}",
                job.name, job.attempts
            );
            self.log(Level::Warn, "scheduler", line);
            return;
        }
        job.status = Status::Failed;
        job.progress = progress;
        let runs = usize::from(job.attempts) + 1;
        let title = format!("{} failed", job.name);
        let description = format!(
            "It ran out of memory after {}. The owner was alerted by {}.",
            count(runs, "attempt"),
            channel.to_string().to_lowercase()
        );
        let failure = toast(title)
            .description(description)
            .variant(ToastVariant::Destructive);
        for toast in self.allowed(vec![failure]) {
            self.notify(toast);
        }
    }

    fn submitted(&mut self, template: usize) {
        let Some((name, owner, source)) = TEMPLATES.get(template) else {
            return;
        };
        // A long queue turns further submissions away.
        if self.count(Status::Queued) >= QUEUE_LIMIT {
            return;
        }
        let id = JobId(self.next_id);
        self.next_id += 1;
        let mut job = Job::new(id, *name, owner, *source);
        job.queue = Queue::ALL[template % Queue::ALL.len()];
        self.jobs.insert(0, job);
        self.log(
            Level::Info,
            "scheduler",
            format!("{name} ({id}) submitted by {owner}"),
        );
        if self.holding() {
            self.fresh.push(id);
        } else {
            self.trim_jobs();
        }
    }

    /// Adds a line from the app itself. The worker's lines come through the
    /// log's channel instead. A paused log holds both back.
    fn log(&mut self, level: Level, service: &str, message: impl Into<String>) {
        let line = data::log_line(level, service, message, self.now());
        self.logs.extend([line]);
    }

    /// The demo clock, in seconds since midnight.
    fn now(&self) -> u32 {
        data::now(self.epoch)
    }

    /// Drops the oldest finished jobs once the list is long, keeping any
    /// that are open in a tab.
    fn trim_jobs(&mut self) {
        while self.jobs.len() > JOB_LIMIT {
            let Some(index) = self.jobs.iter().rposition(|job| {
                job.status.is_finished() && !self.inspectors.contains_key(&job.id)
            }) else {
                return;
            };
            self.jobs.remove(index);
        }
    }

    /// Whether something points at the job list: a menu, a dialog or the
    /// pointer itself. New jobs wait until it stops.
    fn holding(&self) -> bool {
        self.row_menu.is_open()
            || self.menu.is_open()
            || self.list_hovered
            || self.pending.is_some()
            || self.new_job_open
            || self.palette_open
            || self.drawer
    }

    fn settle_list(&mut self) {
        if self.holding() {
            return;
        }
        if !self.fresh.is_empty() {
            self.fresh.clear();
            self.trim_jobs();
        }
    }

    /// Lets the held jobs into the list, from the "new jobs" pill.
    fn show_new(&mut self) {
        self.fresh.clear();
        self.trim_jobs();
    }

    /// Unticks jobs that the search or a filter has hidden, so bulk actions
    /// only ever act on rows people can see.
    fn untick_hidden(&mut self) {
        let shown = self.shown();
        for id in self.table.selected() {
            if !shown.contains(&id) {
                let _ = self.table.update(data_table::Event::Select(id, false));
            }
        }
    }

    /// Starts queued jobs, high priority first, while slots are free.
    fn schedule(&mut self) {
        let settings = self.settings.applied();
        if !settings.scheduler {
            return;
        }
        let slots = usize::from(settings.concurrency);
        let started = data::clock(self.now())[..5].to_owned();
        for queue in Queue::ALL {
            loop {
                if self.count(Status::Running) >= slots {
                    return;
                }
                let Some(job) = self
                    .jobs
                    .iter_mut()
                    .rev()
                    .find(|job| job.status == Status::Queued && job.queue == queue)
                else {
                    break;
                };
                job.status = Status::Running;
                job.started.clone_from(&started);
            }
        }
    }

    /// The simulated worker for the jobs running now, once every channel is open.
    fn worker(&self) -> Option<Worker> {
        let feed = self.feed.clone()?;
        let logs = self.log_sender.clone()?;
        let toasts = self.toast_sender.clone()?;
        let scheduler = self.settings.applied().scheduler;
        let jobs = self
            .jobs
            .iter()
            .filter(|job| scheduler && job.status == Status::Running)
            .map(|job| feed::Running {
                id: job.id,
                name: job.name.clone(),
                progress: job.progress,
                speed: job.speed,
                fails_at: job.fails_at,
            })
            .collect();
        Some(Worker {
            jobs,
            feed,
            logs,
            toasts,
            epoch: self.epoch,
        })
    }

    fn job(&self, id: JobId) -> Option<&Job> {
        self.jobs.iter().find(|job| job.id == id)
    }

    fn job_mut(&mut self, id: JobId) -> Option<&mut Job> {
        self.jobs.iter_mut().find(|job| job.id == id)
    }

    /// Whether a job the table does not hold yet would pass its search
    /// and filters, read through the table's own columns.
    fn matches(&self, job: &Job) -> bool {
        let query = self.table.search().trim().to_lowercase();
        let columns = self.table.visible_columns();
        let filtered = self.table.columns().iter().all(|column| {
            self.table
                .filter(column.id)
                .is_none_or(|filter| filter == column.text(job))
        });
        let searched = query.is_empty()
            || columns
                .iter()
                .filter(|column| column.searchable)
                .any(|column| column.text(job).to_lowercase().contains(&query));
        filtered && searched
    }

    /// How many held jobs the list would show once they are let in.
    fn fresh_shown(&self) -> usize {
        self.fresh
            .iter()
            .filter(|id| self.job(**id).is_some_and(|job| self.matches(job)))
            .count()
    }

    /// The jobs that pass the table's search and filters, in its order.
    fn shown(&self) -> Vec<JobId> {
        self.table
            .filtered_rows()
            .into_iter()
            .map(|job| job.id)
            .collect()
    }

    /// The ticked jobs among the rows on show.
    fn selected(&self) -> Vec<JobId> {
        let shown = self.shown();
        self.table
            .selected()
            .into_iter()
            .filter(|id| shown.contains(id))
            .collect()
    }

    fn count(&self, status: Status) -> usize {
        self.jobs.iter().filter(|job| job.status == status).count()
    }
}

/// The space either side of the page in a window `width` wide.
fn gutter(width: f32) -> f32 {
    if width < NARROW { 16.0 } else { 24.0 }
}

fn retry(job: &mut Job) {
    job.status = Status::Queued;
    job.progress = 0.0;
    job.fails_at = None;
    job.attempts = 0;
}

/// "1 job", "3 jobs": a number and a noun that agrees with it.
fn count(n: usize, noun: &str) -> String {
    if n == 1 {
        format!("1 {noun}")
    } else {
        format!("{n} {noun}s")
    }
}

/// Small secondary text.
fn muted<'a>(content: impl text::IntoFragment<'a>) -> Text<'a> {
    text(content)
        .size(text_size::SM)
        .style(|theme| text::Style {
            color: Some(Tokens::of(theme).muted_foreground),
        })
}

/// Extra small secondary text, for captions and column headings.
fn caption<'a>(content: impl text::IntoFragment<'a>) -> Text<'a> {
    muted(content).size(text_size::XS)
}
