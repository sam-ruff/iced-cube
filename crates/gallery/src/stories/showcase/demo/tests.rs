use iced::futures::StreamExt;
use iced::futures::executor::block_on;
use iced::keyboard::{Key, Modifiers, key::Named};
use iced_cube::context_menu;
use iced_cube::data::data_table;
use iced_cube::data::log_viewer;
use iced_cube::data::property_grid::{self, Value};
use iced_cube::dropdown_menu;
use iced_cube::keys;
use iced_cube::navigation::document_tabs::{self, MenuItem};
use iced_cube::overlay::toast::{self, Variant as ToastVariant};
use iced_cube::primitives::toggle_group;

use super::data::{self, JobId, Queue, Schedule, Status};
use super::feed::{self, Update};
use super::inspector::{Doc, Field, Pane};
use super::settings::{self, Control};
use super::{Example, LOG_LIMIT, Message, Page, Pending, RowAction, ThemeMode, jobs};
use crate::app::ThemeChoice;
use crate::bridge;

fn send(example: &mut Example, message: Message) {
    let _ = example.update(message);
}

fn press(example: &mut Example, key: Key, modifiers: Modifiers) {
    send(example, Message::Key(keys::Event { key, modifiers }));
}

fn named(example: &mut Example, key: Named) {
    press(example, Key::Named(key), Modifiers::empty());
}

fn ctrl_k(example: &mut Example) {
    press(example, Key::Character("k".into()), Modifiers::COMMAND);
}

fn feed(example: &mut Example, updates: Vec<Update>) {
    send(example, Message::Feed(feed::Event::Received(updates)));
}

fn status(example: &Example, id: u32) -> Option<Status> {
    example.job(JobId(id)).map(|job| job.status)
}

fn visible(example: &Example) -> Vec<u32> {
    example.shown().into_iter().map(|id| id.0).collect()
}

fn table(example: &mut Example, event: data_table::Event<JobId>) {
    send(example, Message::Table(event));
}

fn tick(example: &mut Example, id: u32) {
    table(example, data_table::Event::Select(JobId(id), true));
}

fn filter_status(example: &mut Example, status: Status) {
    let value = Some(status.label().to_owned());
    table(example, data_table::Event::Filter(jobs::STATUS, value));
}

fn titles(example: &Example) -> Vec<String> {
    example
        .toasts
        .visible()
        .map(|(_, toast)| toast.title.clone())
        .collect()
}

fn undo_toast(example: &Example) -> toast::Id {
    let Some((id, _)) = example
        .toasts
        .visible()
        .find(|(_, toast)| toast.action.is_some())
    else {
        panic!("no undo toast");
    };
    id
}

#[test]
fn ctrl_k_opens_the_palette_and_closes_it_again() {
    let mut example = Example::default();
    ctrl_k(&mut example);
    assert!(example.palette_open);
    ctrl_k(&mut example);
    assert!(!example.palette_open);
}

#[test]
fn an_open_dialog_keeps_keys_from_the_page() {
    let mut example = Example::default();
    example.go(Page::Jobs);
    send(&mut example, Message::OpenNewJob);
    named(&mut example, Named::ArrowDown);
    ctrl_k(&mut example);
    assert_eq!(example.cursor(), None);
    assert!(!example.palette_open);
}

#[test]
fn palette_commands_switch_pages_and_filter_jobs() {
    let mut example = Example::default();
    example.run(super::Cmd::FailedJobs);
    assert_eq!(example.page.selected(), Some(Page::Jobs));
    let shown = visible(&example);
    assert!(!shown.is_empty());
    assert!(
        shown
            .iter()
            .all(|id| status(&example, *id) == Some(Status::Failed))
    );
    assert_eq!(example.table.filter(jobs::STATUS), Some("Failed"));
}

#[test]
fn my_jobs_filters_by_owner_and_drops_other_filters() {
    let mut example = Example::default();
    filter_status(&mut example, Status::Failed);
    example.run(super::Cmd::MyJobs);
    assert_eq!(example.table.filter(jobs::STATUS), None);
    let shown = example.shown();
    assert!(!shown.is_empty());
    assert!(
        shown
            .iter()
            .all(|id| example.job(*id).is_some_and(|job| job.owner == data::ME))
    );
}

#[test]
fn the_palette_tells_jobs_with_the_same_name_apart() {
    let example = Example::default();
    let palette = example.palette_state();
    let hint = palette
        .groups()
        .iter()
        .flat_map(|group| &group.items)
        .find(|item| item.id == super::Cmd::Open(JobId(1049)))
        .and_then(|item| item.shortcut.clone());
    assert_eq!(hint.as_deref(), Some("JOB-1049"));
}

#[test]
fn arrows_space_and_delete_drive_the_job_list() {
    let mut example = Example::default();
    example.go(Page::Jobs);
    named(&mut example, Named::ArrowDown);
    assert_eq!(example.cursor(), Some(JobId(1041)));
    assert!(
        example.table.is_focused(),
        "the ring shows where the keys go"
    );
    named(&mut example, Named::ArrowDown);
    assert_eq!(example.cursor(), Some(JobId(1042)));

    named(&mut example, Named::Space);
    assert_eq!(example.selected(), [JobId(1042)]);

    named(&mut example, Named::Delete);
    assert_eq!(example.pending, Some(Pending::Delete(JobId(1042))));
    let (title, ..) = example.pending_text();
    assert_eq!(title, "Delete ledger-reconcile (JOB-1042)?");
}

#[test]
fn shift_f10_opens_the_menu_for_the_current_row() {
    let mut example = Example::default();
    example.go(Page::Jobs);
    named(&mut example, Named::ArrowDown);
    press(&mut example, Key::Named(Named::F10), Modifiers::SHIFT);
    assert!(example.row_menu.is_open_on(&JobId(1041)));
    assert_eq!(example.row_menu.position(), None);
}

#[test]
fn bulk_actions_only_touch_the_rows_on_show() {
    let mut example = Example::default();
    filter_status(&mut example, Status::Succeeded);
    table(&mut example, data_table::Event::SelectPage(true));
    assert!(!example.selected().is_empty());
    filter_status(&mut example, Status::Failed);
    tick(&mut example, 1047);
    assert_eq!(example.selected(), [JobId(1047)]);

    send(&mut example, Message::DeleteSelected);
    let (title, ..) = example.pending_text();
    assert_eq!(title, "Delete 1 selected job?");
    send(&mut example, Message::Confirm);
    assert_eq!(status(&example, 1047), None);
    assert_eq!(status(&example, 1048), Some(Status::Succeeded));
    assert_eq!(status(&example, 1049), Some(Status::Succeeded));
}

#[test]
fn a_hidden_row_loses_its_tick() {
    let mut example = Example::default();
    tick(&mut example, 1049);
    assert!(example.table.is_selected(&JobId(1049)));
    table(&mut example, data_table::Event::Search("ledger".into()));
    table(&mut example, data_table::Event::Search(String::new()));
    assert!(!example.table.is_selected(&JobId(1049)));
}

#[test]
fn deleting_can_be_undone_from_the_toast() {
    let mut example = Example {
        pending: Some(Pending::Delete(JobId(1049))),
        ..Example::default()
    };
    send(&mut example, Message::Confirm);
    assert_eq!(status(&example, 1049), None);
    assert!(titles(&example).contains(&"Deleted crm-dedupe (JOB-1049)".to_owned()));

    let id = undo_toast(&example);
    send(&mut example, Message::Toast(toast::Event::Action(id)));
    assert_eq!(status(&example, 1049), Some(Status::Succeeded));
    assert!(titles(&example).contains(&"Restored crm-dedupe".to_owned()));
}

#[test]
fn alt_z_undoes_the_newest_delete_even_behind_other_toasts() {
    let mut example = Example::default();
    for title in ["one", "two", "three"] {
        example.notify(toast::toast(title));
    }
    example.pending = Some(Pending::Delete(JobId(1049)));
    send(&mut example, Message::Confirm);
    assert!(
        titles(&example).contains(&"Deleted crm-dedupe (JOB-1049)".to_owned()),
        "the undo toast shows at once"
    );

    press(&mut example, Key::Character("z".into()), Modifiers::ALT);
    assert_eq!(status(&example, 1049), Some(Status::Succeeded));
}

#[test]
fn undo_puts_several_jobs_back_in_their_places() {
    let mut example = Example::default();
    let order = |example: &Example| example.jobs.iter().map(|job| job.id).collect::<Vec<_>>();
    let before = order(&example);
    tick(&mut example, 1042);
    tick(&mut example, 1045);
    send(&mut example, Message::DeleteSelected);
    send(&mut example, Message::Confirm);
    assert_eq!(example.jobs.len(), before.len() - 2);
    assert!(titles(&example).contains(&"Deleted 2 jobs".to_owned()));

    let id = undo_toast(&example);
    send(&mut example, Message::Toast(toast::Event::Action(id)));
    assert_eq!(order(&example), before);
}

#[test]
fn new_jobs_wait_behind_the_pill_while_a_row_menu_is_open() {
    let mut example = Example::default();
    let row = JobId(1045);
    send(
        &mut example,
        Message::RowMenu(context_menu::Event::Open(row, iced::Point::ORIGIN)),
    );
    let before = visible(&example);
    send(&mut example, Message::Submit);
    assert_eq!(example.fresh.len(), 1);
    assert_eq!(visible(&example), before, "no row moves under the menu");

    send(
        &mut example,
        Message::RowMenu(context_menu::Event::Menu(dropdown_menu::Event::Close)),
    );
    assert!(example.fresh.is_empty());
    assert_eq!(visible(&example).len(), before.len() + 1);
}

#[test]
fn new_jobs_wait_while_the_pointer_is_over_the_list() {
    let mut example = Example::default();
    filter_status(&mut example, Status::Running);
    send(&mut example, Message::ListHover(true));
    let before = example.table.len();

    send(&mut example, Message::Submit);
    assert_eq!(
        example.table.len(),
        before,
        "no row joins under the pointer"
    );
    assert_eq!(example.fresh.len(), 1);
    assert_eq!(
        example.fresh_shown(),
        0,
        "a queued job does not pass the filter"
    );
    send(&mut example, Message::ShowNew);
    assert!(example.fresh.is_empty());
    assert_eq!(example.table.len(), before + 1);
}

#[test]
fn the_table_follows_the_worker() {
    let mut example = Example::default();
    filter_status(&mut example, Status::Running);
    assert!(visible(&example).contains(&1043));
    feed(&mut example, vec![Update::Succeeded(JobId(1043))]);
    assert!(!visible(&example).contains(&1043));
    assert_eq!(
        example.table.row(&JobId(1043)).map(|job| job.status),
        Some(Status::Succeeded)
    );
}

#[test]
fn a_row_that_leaves_the_filter_takes_its_menu_with_it() {
    let mut example = Example::default();
    filter_status(&mut example, Status::Running);
    let row = JobId(1043);
    send(
        &mut example,
        Message::RowMenu(context_menu::Event::Open(row, iced::Point::ORIGIN)),
    );
    assert!(example.row_menu.is_open_on(&row));
    feed(&mut example, vec![Update::Succeeded(row)]);
    assert!(!example.row_menu.is_open(), "no menu is left without a row");

    send(&mut example, Message::Submit);
    assert!(example.fresh.is_empty(), "new jobs are no longer held back");
}

#[test]
fn a_new_job_is_pointed_at_on_whatever_page_it_lands() {
    let mut example = Example::default();
    table(&mut example, data_table::Event::PageSize(5));
    table(&mut example, data_table::Event::Page(1));
    table(&mut example, data_table::Event::Press(JobId(1048)));
    assert_eq!(example.cursor(), Some(JobId(1048)));

    send(&mut example, Message::OpenNewJob);
    send(
        &mut example,
        Message::Draft(super::new_job::Message::Name("tax-export".into())),
    );
    send(
        &mut example,
        Message::Draft(super::new_job::Message::Source(
            iced_cube::forms::combobox::Event::Activate(0),
        )),
    );
    send(
        &mut example,
        Message::Draft(super::new_job::Message::Schedule(Schedule::Once)),
    );
    send(&mut example, Message::CreateJob);
    let created = example.jobs.first().map(|job| job.id);
    assert_ne!(created, Some(JobId(1041)), "the draft was accepted");
    assert_eq!(example.table.page(), 0);
    assert_eq!(example.cursor(), created);
}

#[test]
fn dragging_a_column_edge_keeps_its_width_as_jobs_change() {
    let mut example = Example::default();
    table(
        &mut example,
        data_table::Event::Resize(vec![(jobs::JOB, 320.0)]),
    );
    feed(&mut example, vec![Update::Succeeded(JobId(1043))]);
    send(&mut example, Message::Submit);
    assert_eq!(example.table.width(jobs::JOB), Some(320.0));
}

#[test]
fn on_a_phone_a_tap_opens_the_job() {
    let mut example = Example::default();
    send(
        &mut example,
        Message::Resized(iced::Size::new(390.0, 800.0)),
    );
    table(&mut example, data_table::Event::Press(JobId(1042)));
    assert_eq!(example.active_job(), Some(JobId(1042)));

    let mut example = Example::default();
    table(&mut example, data_table::Event::Press(JobId(1042)));
    assert_eq!(
        example.active_job(),
        None,
        "a desktop press only highlights"
    );
    assert_eq!(example.cursor(), Some(JobId(1042)));
    table(&mut example, data_table::Event::Activate(JobId(1042)));
    assert_eq!(example.active_job(), Some(JobId(1042)));
}

#[test]
fn the_succeeded_total_only_goes_up() {
    let mut example = Example::default();
    let start = example.succeeded;
    example.pending = Some(Pending::ClearFinished);
    send(&mut example, Message::Confirm);
    assert_eq!(example.succeeded, start);

    feed(&mut example, vec![Update::Succeeded(JobId(1043))]);
    feed(&mut example, vec![Update::Succeeded(JobId(1043))]);
    assert_eq!(example.succeeded, start + 1);
}

#[test]
fn the_host_toggle_hands_the_theme_back_to_the_page() {
    let mut example = Example::default();
    example.set_theme(ThemeMode::Dark);
    assert!(example.theme().is_some());
    send(
        &mut example,
        Message::Host(bridge::Event::Theme(ThemeChoice::Light)),
    );
    assert_eq!(example.theme, ThemeMode::System);
    assert!(example.theme().is_none());
    assert!(example.menu.is_checked(super::MenuItem::System));
}

#[test]
fn settings_apply_on_save_and_reset_goes_back_to_the_last_save() {
    let mut example = Example::default();
    let settings = |message| Message::Settings(message);
    send(&mut example, settings(settings::Message::Concurrency(5)));
    assert_eq!(example.settings.applied().concurrency, 3);
    assert!(example.settings.is_dirty());

    send(&mut example, settings(settings::Message::Save));
    assert_eq!(example.settings.applied().concurrency, 5);
    assert!(titles(&example).contains(&"Settings saved".to_owned()));

    send(&mut example, settings(settings::Message::Concurrency(1)));
    send(&mut example, settings(settings::Message::Reset));
    assert_eq!(example.settings.concurrency, 5);
    assert!(!example.settings.is_dirty());
}

#[test]
fn the_scheduler_fills_free_slots_high_priority_first() {
    let mut example = Example::default();
    feed(&mut example, vec![Update::Succeeded(JobId(1043))]);
    assert_eq!(example.count(Status::Running), 3);
    // Both queued jobs are Normal or Low; the Normal one starts first.
    assert_eq!(status(&example, 1046), Some(Status::Running));
    assert_eq!(status(&example, 1045), Some(Status::Queued));
}

#[test]
fn a_paused_scheduler_starts_nothing() {
    let mut example = Example::default();
    example.settings.set_scheduler(false);
    example.settings.saved.retries = 0;
    feed(&mut example, vec![Update::Failed(JobId(1041), 0.5)]);
    assert_eq!(status(&example, 1041), Some(Status::Failed));
    assert_eq!(example.count(Status::Running), 2);
}

#[test]
fn failed_jobs_are_retried_before_the_owner_hears() {
    let mut example = Example::default();
    example.settings.set_scheduler(false);
    example.settings.saved.retries = 1;
    feed(&mut example, vec![Update::Failed(JobId(1041), 0.5)]);
    assert_eq!(status(&example, 1041), Some(Status::Queued));
    assert!(titles(&example).is_empty());

    feed(&mut example, vec![Update::Failed(JobId(1041), 0.5)]);
    assert_eq!(status(&example, 1041), Some(Status::Failed));
    let failure = example
        .toasts
        .visible()
        .find(|(_, toast)| toast.title == "nightly-orders-etl failed")
        .map(|(_, toast)| toast.description.clone());
    assert_eq!(
        failure.flatten().as_deref(),
        Some("It ran out of memory after 2 attempts. The owner was alerted by team chat.")
    );
}

#[test]
fn submissions_come_from_their_own_timer_and_stop_while_the_queue_is_long() {
    let mut example = Example::default();
    example.settings.set_scheduler(false);
    let jobs = example.jobs.len();
    send(&mut example, Message::Submit);
    assert_eq!(example.jobs.len(), jobs + 1);
    for _ in 0..6 {
        send(&mut example, Message::Submit);
    }
    assert_eq!(example.count(Status::Queued), super::QUEUE_LIMIT);
}

#[test]
fn a_scheduled_job_waits_for_its_schedule() {
    let mut example = Example::default();
    send(&mut example, Message::OpenNewJob);
    let draft = |message| Message::Draft(message);
    send(
        &mut example,
        draft(super::new_job::Message::Name("nightly-report".into())),
    );
    send(
        &mut example,
        draft(super::new_job::Message::Source(
            iced_cube::forms::combobox::Event::Activate(0),
        )),
    );
    send(
        &mut example,
        draft(super::new_job::Message::Schedule(Schedule::Nightly)),
    );
    send(&mut example, Message::CreateJob);

    let Some(job) = example.jobs.first() else {
        panic!("the job was created");
    };
    assert_eq!(job.name, "nightly-report");
    assert_eq!(job.status, Status::Scheduled);
    assert_eq!(job.detail(), "Next run: Nightly at 02:00");
}

#[test]
fn a_paused_log_holds_lines_until_it_resumes_up_to_the_limit() {
    let mut example = Example::default();
    let before = example.logs.len();
    send(&mut example, Message::Logs(log_viewer::Event::TogglePause));
    send(&mut example, Message::Refresh);
    assert_eq!(example.logs.len(), before);
    assert_eq!(example.logs.pending(), 1);
    send(&mut example, Message::Logs(log_viewer::Event::TogglePause));
    assert_eq!(example.logs.len(), before + 1);

    send(&mut example, Message::Logs(log_viewer::Event::TogglePause));
    let flood = (0..LOG_LIMIT + 50)
        .map(|_| log_viewer::entry(log_viewer::Level::Info, "flood"))
        .collect();
    send(
        &mut example,
        Message::Logs(log_viewer::Event::Received(flood)),
    );
    assert_eq!(example.logs.pending(), LOG_LIMIT);
}

#[test]
fn worker_lines_arrive_through_the_log_channel() {
    let mut example = Example::default();
    let mut events = Box::pin(log_viewer::stream());
    let Some(ready) = block_on(events.next()) else {
        panic!("the channel opens");
    };
    send(&mut example, Message::Logs(ready));
    let Some(mut sender) = example.log_sender.clone() else {
        panic!("the app keeps the sender for the worker");
    };

    // What the worker does with its clone of the sender.
    let line = data::log_line(log_viewer::Level::Error, "object-store", "disk full", 0);
    let _ = sender.try_send(line);
    let Some(batch) = block_on(events.next()) else {
        panic!("the line arrives");
    };
    send(&mut example, Message::Logs(batch));

    let last = example
        .logs
        .entries()
        .last()
        .map(|entry| entry.message.as_str());
    assert_eq!(last, Some("disk full"));
    assert_eq!(example.logs.count(log_viewer::Level::Error), 1);
}

#[test]
fn the_log_takes_keys_left_on_the_activity_page() {
    let mut example = Example::default();
    example.go(Page::Activity);
    named(&mut example, Named::ArrowUp);
    assert!(example.logs.highlighted().is_some());

    send(
        &mut example,
        Message::Logs(log_viewer::Event::Search("warehouse".into())),
    );
    named(&mut example, Named::Escape);
    assert_eq!(example.logs.query(), "");

    named(&mut example, Named::ArrowRight);
    assert_eq!(
        example.page.selected(),
        Some(Page::Activity),
        "arrows switch pages only while the page tabs have focus"
    );
    ctrl_tab(&mut example);
    assert_eq!(example.page.selected(), Some(Page::Settings));
}

#[test]
fn view_logs_searches_the_log_for_the_job() {
    let mut example = Example::default();
    send(&mut example, Message::ViewLogs(JobId(1041)));
    assert_eq!(example.page.selected(), Some(Page::Activity));
    assert_eq!(example.logs.query(), "nightly-orders-etl");
}

fn open(example: &mut Example, id: u32) {
    send(example, Message::OpenJob(JobId(id)));
}

fn tabs(example: &Example) -> Vec<Doc> {
    example
        .documents
        .documents()
        .iter()
        .map(|document| document.id)
        .collect()
}

fn inspect(example: &mut Example, id: u32, event: property_grid::Event<Field>) {
    send(example, Message::Inspector(JobId(id), event));
}

fn ctrl_tab(example: &mut Example) {
    press(example, Key::Named(Named::Tab), Modifiers::CTRL);
}

#[test]
fn opening_a_job_adds_a_tab_with_its_inspector() {
    let mut example = Example::default();
    assert!(!example.documents_shown(), "the list alone shows no tabs");

    open(&mut example, 1041);
    assert_eq!(example.page.selected(), Some(Page::Jobs));
    assert_eq!(tabs(&example), [Doc::Jobs, Doc::Job(JobId(1041))]);
    assert_eq!(example.active_job(), Some(JobId(1041)));
    assert!(example.documents_shown());
    let Some(inspector) = example.inspectors.get(&JobId(1041)) else {
        panic!("the job has an inspector");
    };
    assert_eq!(
        inspector.grid.value(Field::Name),
        Some(&Value::Text("nightly-orders-etl".into()))
    );
    assert_eq!(inspector.json.value()["queue"], "high");

    open(&mut example, 1041);
    assert_eq!(tabs(&example).len(), 2, "a job opens once");
}

#[test]
fn enter_and_the_row_menu_open_the_current_job() {
    let mut example = Example::default();
    example.go(Page::Jobs);
    named(&mut example, Named::ArrowDown);
    named(&mut example, Named::Enter);
    assert_eq!(example.active_job(), Some(JobId(1041)));

    let id = JobId(1045);
    send(
        &mut example,
        Message::Documents(document_tabs::Event::Activate(Doc::Jobs)),
    );
    send(
        &mut example,
        Message::RowMenu(context_menu::Event::Open(id, iced::Point::ORIGIN)),
    );
    send(
        &mut example,
        Message::RowMenu(context_menu::Event::Menu(dropdown_menu::Event::Activate(
            RowAction::Open,
        ))),
    );
    assert_eq!(example.active_job(), Some(id));
}

#[test]
fn list_keys_leave_an_open_job_alone() {
    let mut example = Example::default();
    open(&mut example, 1042);
    named(&mut example, Named::ArrowDown);
    named(&mut example, Named::Delete);
    assert_eq!(example.cursor(), Some(JobId(1042)));
    assert_eq!(example.pending, None);
}

#[test]
fn editing_a_property_updates_the_job_its_tab_and_its_json() {
    let mut example = Example::default();
    open(&mut example, 1045);

    inspect(
        &mut example,
        1045,
        property_grid::Event::Set(Field::Queue, Value::Text("High".into())),
    );
    assert_eq!(
        example.job(JobId(1045)).map(|job| job.queue),
        Some(Queue::High)
    );

    inspect(&mut example, 1045, property_grid::Event::Edit(Field::Name));
    inspect(
        &mut example,
        1045,
        property_grid::Event::Input(Field::Name, "thumbnails".into()),
    );
    inspect(&mut example, 1045, property_grid::Event::Submit);
    assert_eq!(
        example.job(JobId(1045)).map(|job| job.name.as_str()),
        Some("thumbnails")
    );
    let label = example
        .documents
        .document(Doc::Job(JobId(1045)))
        .map(|tab| tab.label.as_str());
    assert_eq!(label, Some("thumbnails"));
    let Some(inspector) = example.inspectors.get(&JobId(1045)) else {
        panic!("the job is open");
    };
    assert_eq!(inspector.json.value()["name"], "thumbnails");
    assert_eq!(inspector.json.value()["queue"], "high");
}

#[test]
fn an_invalid_name_never_reaches_the_job() {
    let mut example = Example::default();
    open(&mut example, 1045);
    inspect(&mut example, 1045, property_grid::Event::Edit(Field::Name));
    inspect(
        &mut example,
        1045,
        property_grid::Event::Input(Field::Name, "Image Thumbnails".into()),
    );
    assert_eq!(
        example.job(JobId(1045)).map(|job| job.name.as_str()),
        Some("image-thumbnails")
    );
    let error = example
        .inspectors
        .get(&JobId(1045))
        .and_then(|inspector| inspector.grid.error(Field::Name));
    assert_eq!(error, Some("Use lowercase letters, digits and dashes."));
}

#[test]
fn retries_set_on_a_job_override_the_workspace_until_reset() {
    let mut example = Example::default();
    example.settings.set_scheduler(false);
    example.settings.saved.retries = 0;
    open(&mut example, 1041);
    inspect(
        &mut example,
        1041,
        property_grid::Event::Edit(Field::Retries),
    );
    inspect(
        &mut example,
        1041,
        property_grid::Event::Input(Field::Retries, "1".into()),
    );
    assert_eq!(
        example.job(JobId(1041)).and_then(|job| job.retries),
        Some(1)
    );

    feed(&mut example, vec![Update::Failed(JobId(1041), 0.5)]);
    assert_eq!(status(&example, 1041), Some(Status::Queued), "retried once");

    inspect(
        &mut example,
        1041,
        property_grid::Event::Reset(Field::Retries),
    );
    assert_eq!(example.job(JobId(1041)).and_then(|job| job.retries), None);
}

#[test]
fn the_inspector_follows_changes_made_elsewhere() {
    let mut example = Example::default();
    open(&mut example, 1045);
    send(
        &mut example,
        Message::RowMenu(context_menu::Event::Open(JobId(1045), iced::Point::ORIGIN)),
    );
    send(
        &mut example,
        Message::RowMenu(context_menu::Event::Menu(dropdown_menu::Event::Activate(
            RowAction::High,
        ))),
    );
    let queue = example
        .inspectors
        .get(&JobId(1045))
        .and_then(|inspector| inspector.grid.value(Field::Queue).cloned());
    assert_eq!(queue, Some(Value::Text("High".into())));
}

#[test]
fn closing_tabs_drops_their_inspectors_but_never_the_job_list() {
    let mut example = Example::default();
    open(&mut example, 1041);
    open(&mut example, 1042);
    open(&mut example, 1043);

    send(
        &mut example,
        Message::Documents(document_tabs::Event::Close(Doc::Job(JobId(1042)))),
    );
    assert_eq!(
        tabs(&example),
        [Doc::Jobs, Doc::Job(JobId(1041)), Doc::Job(JobId(1043))]
    );
    assert!(!example.inspectors.contains_key(&JobId(1042)));

    send(
        &mut example,
        Message::Documents(document_tabs::Event::Close(Doc::Jobs)),
    );
    send(
        &mut example,
        Message::Documents(document_tabs::Event::Pin(Doc::Jobs, false)),
    );
    assert_eq!(tabs(&example)[0], Doc::Jobs);
    assert_eq!(example.documents.pinned_count(), 1);
    let jobs = example.documents.document(Doc::Jobs);
    assert!(jobs.is_some_and(|doc| !doc.closable && doc.locked));

    // The job list's menu offers neither Close nor Unpin.
    send(
        &mut example,
        Message::Documents(document_tabs::Event::Menu(
            context_menu::Event::OpenFromKeyboard(Doc::Jobs),
        )),
    );
    let offered: Vec<MenuItem> = example
        .documents
        .menu()
        .menu()
        .entries()
        .iter()
        .filter_map(|entry| entry.as_item())
        .map(|item| item.id)
        .collect();
    assert!(!offered.contains(&MenuItem::Close), "{offered:?}");
    assert!(!offered.contains(&MenuItem::Unpin), "{offered:?}");
    send(
        &mut example,
        Message::Documents(document_tabs::Event::Menu(context_menu::Event::Menu(
            dropdown_menu::Event::Close,
        ))),
    );

    send(
        &mut example,
        Message::Documents(document_tabs::Event::CloseAll),
    );
    assert_eq!(tabs(&example), [Doc::Jobs]);
    assert!(example.inspectors.is_empty());
    assert!(!example.documents_shown());
}

#[test]
fn deleting_an_open_job_closes_its_tab() {
    let mut example = Example::default();
    open(&mut example, 1049);
    example.pending = Some(Pending::Delete(JobId(1049)));
    send(&mut example, Message::Confirm);
    assert_eq!(tabs(&example), [Doc::Jobs]);
    assert!(example.inspectors.is_empty());
}

#[test]
fn ctrl_tab_goes_to_exactly_one_component() {
    let mut example = Example::default();
    example.go(Page::Jobs);
    ctrl_tab(&mut example);
    assert_eq!(
        example.page.selected(),
        Some(Page::Activity),
        "with no job open the page tabs own it"
    );

    open(&mut example, 1041);
    open(&mut example, 1042);
    ctrl_tab(&mut example);
    assert_eq!(example.page.selected(), Some(Page::Jobs), "the page stays");
    assert_eq!(
        example.active_job(),
        Some(JobId(1041)),
        "the job tabs switch to the job used before"
    );
    send(
        &mut example,
        Message::Documents(document_tabs::CycleEnd.into()),
    );

    // Ctrl+[ and Ctrl+] reach the page in a browser, which keeps Ctrl+Tab.
    press(&mut example, Key::Character("]".into()), Modifiers::CTRL);
    assert_eq!(example.active_job(), Some(JobId(1042)));

    example.go(Page::Activity);
    ctrl_tab(&mut example);
    assert_eq!(
        example.page.selected(),
        Some(Page::Settings),
        "the job tabs are out of sight, so the page tabs own it again"
    );
    assert_eq!(example.active_job(), Some(JobId(1042)));
}

#[test]
fn arrows_leave_the_page_alone_beside_an_open_job() {
    let mut example = Example::default();
    open(&mut example, 1041);
    named(&mut example, Named::ArrowRight);
    assert_eq!(example.page.selected(), Some(Page::Jobs));
}

#[test]
fn ctrl_k_opens_the_palette_over_an_open_job() {
    let mut example = Example::default();
    open(&mut example, 1041);
    ctrl_k(&mut example);
    assert!(example.palette_open);
    ctrl_tab(&mut example);
    assert_eq!(
        example.active_job(),
        Some(JobId(1041)),
        "the palette keeps keys from the tabs"
    );
}

#[test]
fn the_palette_opens_jobs_in_tabs() {
    let mut example = Example::default();
    example.run(super::Cmd::Open(JobId(1047)));
    assert_eq!(example.active_job(), Some(JobId(1047)));
}

#[test]
fn trimming_keeps_jobs_that_are_open() {
    let mut example = Example::default();
    example.settings.set_scheduler(false);
    open(&mut example, 1049);
    for job in &mut example.jobs {
        job.status = Status::Succeeded;
    }
    for _ in 0..12 {
        send(&mut example, Message::Submit);
        for job in &mut example.jobs {
            if job.status == Status::Queued {
                job.status = Status::Succeeded;
            }
        }
    }
    assert!(example.job(JobId(1049)).is_some());
    assert_eq!(tabs(&example).len(), 2);
}

/// Renders the demo at `size` with the Jobs page showing job 1041.
fn render_open_job(example: &Example, size: iced::Size) -> Vec<&'static str> {
    use iced_test::simulator::Simulator;

    iced_cube::theme::set_font(crate::FONT);
    let settings = iced::Settings {
        default_font: crate::FONT,
        fonts: crate::FONT_FILES
            .iter()
            .map(|font| (*font).into())
            .collect(),
        ..iced::Settings::default()
    };
    let mut ui = Simulator::with_size(settings, size, example.view());
    ["All jobs", "Queue", "Properties"]
        .into_iter()
        .filter(|label| ui.find(*label).is_ok())
        .collect()
}

#[test]
fn a_wide_window_shows_the_inspector_beside_the_json() {
    let mut example = Example::default();
    let size = iced::Size::new(1280.0, 800.0);
    send(&mut example, Message::Resized(size));
    open(&mut example, 1041);
    let shown = render_open_job(&example, size);
    assert!(shown.contains(&"All jobs"), "{shown:?}");
    assert!(shown.contains(&"Queue"), "{shown:?}");
    assert!(!shown.contains(&"Properties"), "no switch: {shown:?}");
}

#[test]
fn a_narrow_window_switches_between_the_inspector_and_the_json() {
    let mut example = Example::default();
    let size = iced::Size::new(390.0, 800.0);
    send(&mut example, Message::Resized(size));
    open(&mut example, 1041);
    let shown = render_open_job(&example, size);
    assert!(shown.contains(&"Properties"), "{shown:?}");
    assert!(shown.contains(&"Queue"), "{shown:?}");

    send(
        &mut example,
        Message::Pane(toggle_group::Event::Toggle(Pane::Json)),
    );
    let shown = render_open_job(&example, size);
    assert!(shown.contains(&"Properties"), "{shown:?}");
    assert!(!shown.contains(&"Queue"), "{shown:?}");
}

#[test]
fn notification_settings_filter_worker_toasts() {
    let mut example = Example::default();
    let batch = || {
        vec![
            toast::toast("done").variant(ToastVariant::Success),
            toast::toast("broke").variant(ToastVariant::Destructive),
        ]
    };
    assert_eq!(example.allowed(batch()).len(), 2);
    example.settings.saved.failures_only = true;
    assert_eq!(example.allowed(batch()).len(), 1);
    example.settings.saved.toasts = false;
    assert!(example.allowed(batch()).is_empty());
}

#[test]
fn pausing_says_how_many_jobs_it_paused() {
    let mut example = Example::default();
    tick(&mut example, 1041);
    tick(&mut example, 1045);
    send(&mut example, Message::PauseSelected);
    assert!(example.selected().is_empty(), "pausing clears the ticks");
    assert!(titles(&example).contains(&"Paused 1 job".to_owned()));
    assert_eq!(status(&example, 1045), Some(Status::Queued));
}

#[test]
fn settings_keys_move_the_cursor_and_change_the_control() {
    let mut example = Example::default();
    example.go(Page::Settings);
    named(&mut example, Named::ArrowDown);
    assert_eq!(example.settings.current, Control::Concurrency);
    named(&mut example, Named::ArrowRight);
    assert_eq!(example.settings.concurrency, 4);
    named(&mut example, Named::End);
    assert_eq!(example.settings.concurrency, 6);
    named(&mut example, Named::ArrowUp);
    named(&mut example, Named::Space);
    assert!(!example.settings.scheduler);
}

#[test]
fn only_ctrl_tab_switches_pages_from_anywhere() {
    let mut example = Example::default();
    for key in [Named::ArrowRight, Named::End, Named::Home] {
        named(&mut example, key);
        assert_eq!(example.page.selected(), Some(Page::Overview), "{key:?}");
    }
    ctrl_tab(&mut example);
    assert_eq!(example.page.selected(), Some(Page::Jobs));
}

#[test]
fn the_row_menu_changes_the_queue() {
    let mut example = Example::default();
    let id = JobId(1045);
    send(
        &mut example,
        Message::RowMenu(context_menu::Event::Open(id, iced::Point::ORIGIN)),
    );
    assert!(example.row_menu.is_open_on(&id));
    assert_eq!(example.cursor(), Some(id));
    send(
        &mut example,
        Message::RowMenu(context_menu::Event::Menu(dropdown_menu::Event::Activate(
            RowAction::High,
        ))),
    );
    assert_eq!(example.job(id).map(|job| job.queue), Some(Queue::High));
    assert!(!example.row_menu.is_open());
}

#[test]
fn on_a_narrow_window_the_sidebar_opens_as_a_dialog() {
    let mut example = Example::default();
    send(
        &mut example,
        Message::Resized(iced::Size::new(390.0, 800.0)),
    );
    example.run(super::Cmd::ToggleSidebar);
    assert!(example.drawer);
    assert!(example.sidebar, "the wide layout keeps its sidebar");

    send(
        &mut example,
        Message::Resized(iced::Size::new(1400.0, 800.0)),
    );
    assert!(!example.drawer);
    example.run(super::Cmd::ToggleSidebar);
    assert!(!example.sidebar);
}

fn jobs_ui(example: &Example, size: iced::Size) -> iced_test::simulator::Simulator<'_, Message> {
    iced_cube::theme::set_font(crate::FONT);
    let settings = iced::Settings {
        default_font: crate::FONT,
        fonts: crate::FONT_FILES
            .iter()
            .map(|font| (*font).into())
            .collect(),
        ..iced::Settings::default()
    };
    iced_test::simulator::Simulator::with_size(settings, size, example.view())
}

fn jobs_at(size: iced::Size) -> Example {
    let mut example = Example::default();
    send(&mut example, Message::Resized(size));
    example.go(Page::Jobs);
    example
}

#[test]
fn the_job_list_is_a_table_with_filters_and_a_columns_menu() {
    let size = iced::Size::new(1280.0, 800.0);
    let example = jobs_at(size);
    let mut ui = jobs_ui(&example, size);
    for label in [
        "Job",
        "Owner",
        "Queue",
        "Progress",
        "Owner: All",
        "Status: All",
        "Columns",
        "nightly-orders-etl",
        "Showing 1-9 of 9, 0 selected",
    ] {
        assert!(ui.find(label).is_ok(), "{label}");
    }
}

#[test]
fn dragging_a_heading_edge_in_the_job_list_resizes_the_column() {
    use iced::mouse;

    let size = iced::Size::new(1280.0, 800.0);
    let mut example = jobs_at(size);
    let mut ui = jobs_ui(&example, size);
    let owner = ui.find("Owner").expect("heading").bounds();
    let status = ui.find("Queue").expect("heading").bounds();
    // The Owner column ends where the Queue column's padding begins.
    let from = iced::Point::new(status.x - 12.0, owner.center_y());
    let to = iced::Point::new(from.x + 60.0, from.y);
    ui.point_at(from);
    let _ = ui.simulate([iced::Event::Mouse(mouse::Event::ButtonPressed(
        mouse::Button::Left,
    ))]);
    ui.point_at(to);
    let _ = ui.simulate([
        iced::Event::Mouse(mouse::Event::CursorMoved { position: to }),
        iced::Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
    ]);
    let messages: Vec<Message> = ui.into_messages().collect();
    for message in messages {
        send(&mut example, message);
    }
    assert!(example.table.width(jobs::OWNER).is_some(), "the edge moved");
    assert!(
        example.table.width(jobs::JOB).is_some(),
        "the column before it holds still"
    );
    assert_eq!(example.table.sort(), None, "a drag does not sort");

    let mut ui = jobs_ui(&example, size);
    let moved = ui.find("Queue").expect("heading").bounds();
    assert_eq!((moved.x - status.x).round(), 60.0);
}

#[test]
fn on_a_phone_the_job_list_becomes_cards() {
    let size = iced::Size::new(390.0, 800.0);
    let example = jobs_at(size);
    let mut ui = jobs_ui(&example, size);
    assert!(ui.find("nightly-orders-etl").is_ok());
    assert!(ui.find("Select all").is_ok(), "cards have no header row");
    assert!(ui.find("Status: All").is_ok());
    assert!(ui.find("Default order").is_ok(), "a select sorts the cards");
}

#[test]
fn the_job_list_footer_stays_on_screen_at_every_width() {
    for width in [390.0, 700.0, 1000.0, 1500.0] {
        let size = iced::Size::new(width, 800.0);
        let example = jobs_at(size);
        let mut ui = jobs_ui(&example, size);
        let pager = ui.find("Page 1 of 1").expect("pager").bounds();
        assert!(pager.height > 0.0, "{width}: {pager:?}");
        assert!(pager.y + pager.height <= size.height, "{width}: {pager:?}");
    }
}
