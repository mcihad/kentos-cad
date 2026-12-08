//! What the program does after every message, in this order (shell/after.rs; plan/bakim.md BK-33): each feature
//! looks at what the message changed. The list stands at the crate's root, above the layers, like the list of
//! windows (dialog_list.rs): the shell's update walks it and names no feature.
//!
//! A new hook adds its row here. A row that must come after another says so (`.after`); the test below holds every
//! row to what it says.

use std::time::Instant;

use iced::Task;

use crate::after::{Hook, hook};

pub(crate) static AFTER: &[Hook] = &[
    // A window resized since the last message keeps its size (dialog_sizes.rs, docs/adr/0746).
    hook!(dialog_sizes, |app, _pass| app.dialog_sizes.write_changed()),
    // A template's run ends with its tool (templates.rs).
    hook!(follow_template),
    // The running command's preview follows a view change and a tool run over it (navigation.rs, docs/adr/0283).
    hook!(follow_view, |app, pass| app.follow_view(&pass.view)),
    // Another drawing goes back to one view (split_view.rs).
    hook!(follow_split),
    // A lock that changes with the pointer still shows at once (locks.rs).
    hook!(repoint, |app, pass| {
        if pass
            .locks
            .is_some_and(|locks| locks != (app.locks.length, app.locks.toward))
        {
            app.repoint();
        }
    }),
    // The geometry store takes the drawing's changes; the selection lets go of what is gone (app/update.rs).
    hook!(follow_document),
    // Önceki's history follows the drawing's UCS (ucs.rs, docs/adr/0261 §1).
    hook!(follow_ucs),
    // The sheets follow the project and the drawing (sheets.rs).
    hook!(follow_sheets),
    hook!(follow_wall_view),
    hook!(follow_selection_layers),
    hook!(follow_scene_browse),
    hook!(follow_selection_tab),
    // The key tips follow what the ribbon shows now (ribbon_keys.rs): the selection's tab is followed first, so the
    // keyboard's targets are those of the tab on screen.
    hook!(refresh_key_tips).after(&["follow_selection_tab"]),
    hook!(dialog_back),
    // The edited data layers' unsaved rows outlined (data_edits.rs, docs/adr/9103 §5).
    hook!(data_edits_tasks),
    // The project's pending data edits kept beside it follow its tables (data_journal.rs, docs/adr/9111 §3).
    hook!(journal_tasks),
    hook!(text_field_tasks),
    hook!(paragraph_tasks),
    hook!(blocks_tasks),
    hook!(template_editor_tasks),
    hook!(attribute_values_tasks),
    hook!(find_replace_tasks),
    hook!(text_file_tasks),
    hook!(image_file_tasks),
    // A drawn object's form (forms/mod.rs, docs/adr/0403 §4).
    hook!(open_form_on_create),
    // The attachments' photos the shell shows, decoded off the thread (attachments.rs).
    hook!(photo_tasks),
    hook!(raster_values_tasks),
    hook!(service_info_tasks),
    hook!(cloud_query_tasks),
    // Bilgi's clicks on the data layers, asked of their sources (data_info.rs, docs/adr/9101 §6).
    hook!(data_info_tasks),
    // A data layer's table: its pages read from its source (features/data.rs, docs/adr/9102 §5).
    hook!(data_table_tasks),
    // Its selected rows outlined on the map (data_selection.rs).
    hook!(data_selection_tasks),
    // The data layers' rows İstatistik and Grafik count, read from their sources (data_rows.rs, docs/adr/9130).
    hook!(data_rows_tasks),
    // A measuring tool snaps to every shown data layer's rows (measure_box.rs, docs/adr/9351).
    hook!(snap_data, |app, _pass| crate::data_view::service()
        .snap_all(app.measuring())),
    // The data layers' fields İstatistik and Grafik count, counted by their sources (data_counts.rs, docs/adr/9181).
    hook!(data_counts_tasks),
    // The data layers' rows the inspector says, counted by their sources (source_counts.rs, docs/adr/9340).
    hook!(source_counts_tasks),
    // A database table's mark asked while Topoloji shows a check that read one (topology/, docs/adr/9182).
    hook!(topology_marks_tasks),
    // Seç's clicks and boxes on the data layers, asked of their sources (data_pick.rs, docs/adr/9103 §5).
    hook!(data_pick_tasks),
    // The counted layers' class counts, asked again when their style or data changed (layer_classes.rs).
    hook!(layer_classes_tasks),
    // Konumdan adres's places, asked on the address thread or of a provider (address/).
    hook!(address_tasks),
    // The commands the tools asked for (asked.rs).
    hook!(command_tasks),
    // An extension's map tool: the shape drawn, run through its code (extensions/runner.rs).
    hook!(ext_capture_tasks),
    // A panel's point picked on the map: its field's onChange command (extensions/panel_points.rs).
    hook!(ext_point_tasks),
    // The Python environment of an extension the manager chose itself (extensions/environment.rs).
    hook!(ext_look_tasks),
    hook!(follow_hover),
    hook!(follow_tracking),
    // The grids the project's datum choices name, read into the core (grids.rs).
    hook!(follow_grids),
    // The modules' work that follows the window: Mimari's underlay models read, their plan drawn (underlays.rs).
    hook!(modules_follow),
    // The rows round a bound layer's part, the obstacles of its labels at the part's edge (band_ghosts.rs).
    hook!(follow_bands),
    hook!(follow_history),
    // A call that asked about vertices with Zs and vertices without opens its card (mixed_notice.rs, docs/adr/9407 §4).
    hook!(follow_mixed),
    // The drawing's new calls join Komut geçmişi before the log is followed (history/).
    hook!(follow_log, |app, _pass| app.follow_log(Instant::now())).after(&["follow_history"]),
    // The operations and selections as code in the Python console when asked (python/echo.rs).
    hook!(follow_python_echo),
    // The sheet templates' library follows the sign-in and the connection (sheet_library.rs).
    hook!(follow_sheet_library, |app, _pass| app
        .follow_sheet_library(Instant::now())),
    // The windows of their own follow what is open (windows/, docs/adr/8060); 3B görünüm follows the drawing first,
    // so a window it closes goes in the same pass (scene3d_window.rs).
    hook!(own_windows, |app, _pass| {
        let scene3d = app.follow_scene3d();
        app.follow_ifc_viewer();
        Task::batch([scene3d, app.follow_windows()])
    }),
    hook!(follow_layout, |app, _pass| app
        .follow_layout(Instant::now())),
    hook!(follow_navigation, |app, _pass| app
        .follow_navigation(Instant::now())),
    // The data layers' boxes and outlines Tümünü göster and Genel bakış asked for, read from their sources
    // (data_extents.rs, docs/adr/9327): after the overview, which asks for them as it draws.
    hook!(data_extents_tasks)
        .after(&["follow_navigation"])
        .apart(),
    // İstatistik and Grafik keep the layer they read (charts/).
    hook!(follow_charts),
    // Bilgi's card goes with its tool and its object (info_card.rs).
    hook!(follow_info_card),
    // The online geocoding answers only beside its own shown basemap (address/online.rs).
    hook!(follow_address),
    hook!(cloud_after, |app, _pass| app.cloud_after(Instant::now())),
    #[cfg(target_os = "macos")]
    hook!(follow_accessibility, |app, pass| app
        .follow_accessibility(pass.pointer_only))
    .apart(),
];

#[cfg(test)]
mod tests {
    use super::AFTER;

    /// The list keeps its own order: every hook is there once and comes after the hooks its row names.
    #[test]
    fn every_hook_is_there_once_and_after_what_it_names() {
        let mut seen: Vec<&str> = Vec::new();
        for hook in AFTER {
            assert!(
                !seen.contains(&hook.name),
                "{} is twice in the list",
                hook.name
            );
            for before in hook.after {
                assert!(
                    seen.contains(before),
                    "{} must come after {before}",
                    hook.name
                );
            }
            seen.push(hook.name);
        }
    }

    /// What every message pays for the list (plan/bakim.md BK-33, the review's C4): each hook's time over pointer
    /// moves across the drawing area, with the sample drawing and with twenty thousand objects more, with no tool
    /// and with a line being drawn. A measurement a person reads, so it does not run with the rest:
    /// `cargo test -p kentos-desktop --lib after_list::tests::cost -- --ignored --nocapture` (add `--release` for
    /// numbers to compare).
    ///
    /// The hooks' tasks are dropped, not run: what is read is what the update itself spends on the thread.
    #[test]
    #[ignore = "a measurement a person reads"]
    fn cost() {
        use std::time::{Duration, Instant};

        use iced::{Point, Rectangle, Size};

        use crate::after::Pass;
        use crate::app::{App, Message};
        use crate::viewport::Event;

        const PASSES: u32 = 2_000;
        let place = |n: u32| Point::new(200.0 + (n % 500) as f32, 150.0 + (n % 300) as f32);
        let moved = |n: u32| Message::Viewport(Event::Moved(place(n)));
        let micros = |d: Duration| d.as_secs_f64() * 1e6 / f64::from(PASSES);
        for (extra, line) in [(0, false), (0, true), (20_000, false), (20_000, true)] {
            let (mut app, _) = App::boot(None);
            let drawing = crate::files_testing::drawing(extra);
            let _ = app.update(Message::Opened(Some(Ok(Box::new(drawing)))));
            let area = Rectangle::new(Point::ORIGIN, Size::new(1000.0, 700.0));
            let _ = app.update(Message::Viewport(Event::Resized(area)));
            if line {
                let _ = app.update(Message::Run("tool.line"));
                for event in [
                    Event::Moved(place(0)),
                    Event::Pressed(place(0)),
                    Event::Released(place(0)),
                ] {
                    let _ = app.update(Message::Viewport(event));
                }
            }
            // The first passes fill what is kept from one message to the next.
            for n in 0..50 {
                let _ = app.update(moved(n));
            }
            // The whole update, as the program runs it.
            let started = Instant::now();
            for n in 0..PASSES {
                drop(app.update(moved(n)));
            }
            let whole = started.elapsed();
            // Its parts, each timed on its own (a timer's own cost, some tens of nanoseconds, is in every reading).
            let (mut before, mut handling) = (Duration::ZERO, Duration::ZERO);
            let mut times = vec![Duration::ZERO; AFTER.len()];
            for n in 0..PASSES {
                let message = moved(n);
                let started = Instant::now();
                let pass = Pass::before(&app, &message);
                before += started.elapsed();
                let started = Instant::now();
                drop(app.handle(message));
                handling += started.elapsed();
                for (hook, time) in AFTER.iter().zip(&mut times) {
                    let started = Instant::now();
                    drop((hook.run)(&mut app, &pass));
                    *time += started.elapsed();
                }
            }
            let hooks: Duration = times.iter().sum();
            println!(
                "\n{} objects, {}: a pointer move takes {:.1} µs; the message itself {:.1}, the {} hooks {:.1}, \
                 the state before {:.2}",
                13 + extra,
                if line {
                    "a line being drawn"
                } else {
                    "no tool"
                },
                micros(whole),
                micros(handling),
                AFTER.len(),
                micros(hooks),
                micros(before),
            );
            let mut rows: Vec<(&str, Duration)> =
                AFTER.iter().map(|hook| hook.name).zip(times).collect();
            rows.sort_by_key(|row| std::cmp::Reverse(row.1));
            for (name, time) in rows.iter().take(12) {
                println!("  {:>8.2} µs  {name}", micros(*time));
            }
            let rest: Duration = rows.iter().skip(12).map(|row| row.1).sum();
            println!("  {:>8.2} µs  the other {}", micros(rest), rows.len() - 12);
        }
    }
}
