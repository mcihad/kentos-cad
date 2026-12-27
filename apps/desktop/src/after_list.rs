//! What the program does after every message, in this order (shell/after.rs): each feature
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
    // The groups picking follows are the drawing's now (groups.rs, docs/adr/9508).
    hook!(follow_groups).after(&["follow_document"]),
    // Önceki's history follows the drawing's UCS (ucs.rs, docs/adr/0261 §1).
    hook!(follow_ucs),
    // The sheets follow the project and the drawing (sheets.rs).
    hook!(follow_sheets),
    hook!(follow_wall_view),
    hook!(follow_selection_layers),
    hook!(follow_scene_browse),
    hook!(follow_selection_tab),
    hook!(follow_activity),
    // The key tips follow what the ribbon shows now (ribbon_keys.rs): the selection's tab is followed first, so the
    // keyboard's targets are those of the tab on screen.
    hook!(refresh_key_tips).after(&["follow_selection_tab"]),
    hook!(dialog_back),
    // Metni düzenle opens its field before the field's own tasks (add_selected.rs).
    hook!(picked_for_tasks),
    hook!(text_field_tasks).after(&["picked_for_tasks"]),
    hook!(paragraph_tasks),
    hook!(blocks_tasks),
    hook!(template_editor_tasks),
    hook!(attribute_values_tasks),
    hook!(find_replace_tasks),
    hook!(text_file_tasks),
    hook!(image_file_tasks),
    // The attachments' photos the shell shows, decoded off the thread (attachments.rs).
    hook!(photo_tasks),
    // An extension's drawing tool: the shape drawn, run through its code (extensions/runner.rs).
    hook!(ext_capture_tasks),
    // Yazdır's page after its rectangle was picked on the drawing (plot_window.rs).
    hook!(plot_tasks),
    // A panel's point picked on the drawing: its field's onChange command (extensions/panel_points.rs).
    hook!(ext_point_tasks),
    // The Python environment of an extension the manager chose itself (extensions/environment.rs).
    hook!(ext_look_tasks),
    // An extension's panel in sight is filled for the drawing in front (extensions/panel_document.rs).
    hook!(ext_document_tasks),
    // A run of an extension's command is told by a notice while its panel is out of sight (extensions/run_notice.rs).
    hook!(ext_run_notices).after(&["ext_document_tasks"]),
    hook!(follow_hover),
    hook!(follow_tracking),
    // The modules' work that follows the window: Mimari's underlay models read, their plan drawn (underlays.rs).
    hook!(modules_follow),
    hook!(follow_history),
    // A call that asked about vertices with Zs and vertices without opens its card (mixed_notice.rs, docs/adr/9407 §4).
    hook!(follow_mixed),
    // The drawing's new calls join Komut geçmişi before the log is followed (history/).
    hook!(follow_log, |app, _pass| app.follow_log(Instant::now())).after(&["follow_history"]),
    // The operations and selections as code in the Python console when asked (python/echo.rs).
    hook!(follow_python_echo),
    // The windows of their own follow what is open (windows/, docs/adr/8060); 3B görünüm follows the drawing first,
    // so a window it closes goes in the same pass (scene3d_window.rs).
    hook!(own_windows, |app, _pass| {
        let scene3d = app.follow_scene3d();
        app.follow_ifc_viewer();
        Task::batch([scene3d, app.follow_windows()])
    }),
    // An agent's run of an extension's command whose process went without a word is over (extensions/agent_runs.rs).
    hook!(ext_agent_lost, |app, _pass| {
        app.ext_agent_lost();
        Task::none()
    }),
    // A call of Asistan's that waited for an extension's run to end is run once none goes (assistant/mod.rs).
    hook!(assistant_next).after(&["ext_agent_lost"]),
    // The panels Asistan folded for its room open again when it leaves the front (assistant/drawn.rs).
    hook!(assistant_room, |app, _pass| {
        app.assistant_room_given_back();
        Task::none()
    }),
    hook!(follow_layout, |app, _pass| app
        .follow_layout(Instant::now())),
    hook!(follow_navigation, |app, _pass| app
        .follow_navigation(Instant::now())),
    // Bilgi's card goes with its tool and its object (info_card.rs).
    hook!(follow_info_card),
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

    /// What every message pays for the list (the review's C4): each hook's time over pointer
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
