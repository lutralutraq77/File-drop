use super::*;

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

/// Every word on the screen, one part a line.
fn seen(app: &App) -> String {
    fn buttons(all: &[Button]) -> String {
        all.iter()
            .map(|b| format!("[{}{}{}]", b.label, if b.solid { "*" } else { "" }, if b.enabled { "" } else { " off" }))
            .collect()
    }
    fn parts(all: &[Part]) -> String {
        all.iter()
            .map(|p| match p {
                Part::Heading(t) | Part::Label(t) | Part::Text(t) | Part::Dim(t) | Part::Problem(t) => format!("{t}\n"),
                Part::Cards(all) => all.iter().map(|c| format!("{} ({})\n", c.name, c.note)).collect(),
                Part::List(rows) => rows
                    .iter()
                    .map(|r| {
                        let note: String = r.note.iter().map(|w| w.text.as_str()).collect();
                        format!("- {} {note} {}{}\n", r.title, r.end, buttons(r.button.as_slice()))
                    })
                    .collect(),
                Part::Buttons(all) | Part::Choice(all) => buttons(all) + "\n",
                Part::Field { label, value, button, .. } => {
                    format!("{label}: {value} {}\n", buttons(button.as_slice()))
                }
                Part::Symbols(all) => all.join(" ") + "\n",
                Part::Progress(n, t) => format!("{n}/20 {t}\n"),
                Part::Group(all) => parts(all),
            })
            .collect()
    }
    let s = app.screen();
    let foot =
        s.foot.map_or(String::new(), |(w, b)| w.iter().map(|w| w.text.as_str()).collect::<String>() + &buttons(&b));
    let dialog =
        s.dialog.map_or(String::new(), |d| format!("\n== {}\n{}{}", d.title, parts(&d.body), buttons(&d.buttons)));
    buttons(&s.tabs) + "\n" + &parts(&s.body) + &foot + &dialog
}

#[track_caller]
fn sees(app: &App, text: &str) {
    assert!(seen(app).contains(text), "{text:?} isn't in:\n{}", seen(app));
}

#[track_caller]
fn misses(app: &App, text: &str) {
    assert!(!seen(app).contains(text), "{text:?} is in:\n{}", seen(app));
}

fn typed(app: &mut App, id: &str, text: &str) {
    app.typing(id, text);
    app.enter();
}

/// Picks the first two files and sends them.
fn sending(on: On, to: &str, situation: &str) -> App {
    let mut app = App::new(on);
    app.tap(&format!("try:{situation}"));
    app.tap(&format!("to:{to}"));
    for file in &made_up::files(on)[..2] {
        app.tap(&format!("file:{}", file.name));
    }
    app.tap("picked");
    app
}

fn getting(on: On, situation: &str) -> App {
    let mut engine = MadeUp::new(on);
    engine.meet(if on == On::Phone { "pc" } else { "phone" });
    let mut app = App::with(on, Box::new(engine));
    app.tap(&format!("try:{situation}"));
    app.tap("try:get");
    app
}

#[test]
fn the_first_screen() {
    let app = App::new(On::Computer);
    sees(
        &app,
        "[Send*][Received][Settings]\nPick a device\nPocket phone (New)\nOld laptop (Yours)\nGuest tablet (New)\n[Choose files]",
    );
    assert_eq!(app.next(), None, "nothing to do while nobody taps");
    sees(&App::new(On::Phone), "Desk computer (New)");
}

#[test]
fn files_are_chosen_changed_and_cleared() {
    let mut app = App::new(On::Computer);
    app.tap("choose");
    sees(&app, "[Cancel][Choose files off]");
    app.tap("file:Mountain hut.jpg");
    sees(&app, "- Mountain hut.jpg 6.4 MB Chosen");
    sees(&app, "[Choose 1 file*]");
    app.tap("file:Holiday plan.pdf");
    app.tap("picked");
    sees(&app, "Send to\n");
    sees(&app, "2 files7.7 MB[Change][Clear]");
    app.tap("choose");
    app.tap("file:Holiday plan.pdf");
    app.tap("leave");
    sees(&app, "2 files");
    app.tap("choose");
    app.tap("file:Holiday plan.pdf");
    app.tap("picked");
    sees(&app, "Mountain hut.jpg6.4 MB");
    app.tap("unpick");
    sees(&app, "Pick a device");
}

#[test]
fn a_new_device_compares_symbols_once() {
    let mut app = sending(On::Computer, "phone", "Home");
    sees(&app, "Same symbols on both screens?");
    sees(&app, "[They don’t match][They match*]");
    assert_eq!(app.next(), Some(ms(1500)));
    app.tap("match");
    sees(&app, "Now confirm on Pocket phone.\n[Cancel]");
    app.at(ms(1499));
    sees(&app, "Now confirm");
    app.at(ms(1500));
    sees(&app, "Waiting for Pocket phone\n- Holiday plan.pdf 1.3 MB \n- Mountain hut.jpg 6.4 MB \n[Cancel sending]");
    app.at(ms(3000));
    sees(&app, "Sending to Pocket phone");
    sees(&app, "0/20 0 KB of 7.7 MB\n[Stop sending]");
    assert_eq!(app.next(), Some(ms(3100)));
    app.at(ms(3000 + 1827));
    sees(&app, "10/20 3.9 MB of 7.7 MB");
    app.at(ms(3000 + 3654));
    sees(&app, "Sent to Pocket phone\n2 files\n[Done*]");
    assert_eq!(app.next(), None);
    app.tap("done");
    sees(&app, "Pick a device\nPocket phone (Yours)");
    app.tap("to:phone");
    app.tap("file:Recipe cards.pdf");
    app.tap("picked");
    sees(&app, "Waiting for Pocket phone");
}

#[test]
fn the_other_side_can_match_first() {
    let mut app = sending(On::Computer, "tablet", "Home");
    app.at(ms(2000));
    sees(&app, "[They match*]");
    assert_eq!(app.next(), None);
    app.tap("match");
    sees(&app, "Waiting for Guest tablet");
}

#[test]
fn different_symbols_stop_everything() {
    let mut app = sending(On::Phone, "pc", "Home");
    app.tap("differ");
    sees(
        &app,
        "Not connected\nThe symbols were different, so this may be a stranger’s device. Nothing was sent.\n[Close]",
    );
    misses(&app, "Try again");
    app.at(ms(9000));
    app.tap("done");
    sees(&app, "Desk computer (New)");
}

#[test]
fn receiving_needs_a_yes() {
    let mut app = getting(On::Computer, "Home");
    sees(
        &app,
        "Pocket phone wants to send you 2 files\n- Lake at dusk.jpg 4.2 MB \n- Tram stop.jpg 2.8 MB \nSaves to ~/Downloads.\n[Decline][Accept*]",
    );
    assert_eq!(app.next(), None);
    app.at(ms(60_000));
    sees(&app, "[Accept*]");
    app.tap("yes");
    sees(&app, "Getting files from Pocket phone");
    app.at(ms(70_000));
    sees(&app, "Received from Pocket phone\nSaved to ~/Downloads.\n- Lake at dusk.jpg 4.2 MB Open");
    app.tap("done");
    app.tap("page:received");
    sees(
        &app,
        "- Lake at dusk.jpg 4.2 MB from Pocket phone Open\n- Tram stop.jpg 2.8 MB from Pocket phone Open\n- Window view.jpg 3.6 MB from Old laptop Open\n[Clear list]",
    );
    app.tap("clear");
    sees(&app, "Nothing received yet");
}

#[test]
fn a_new_sender_compares_symbols_and_then_asks() {
    let mut app = App::new(On::Phone);
    app.tap("try:get");
    app.at(ms(1500));
    app.tap("match");
    sees(&app, "Desk computer wants to send you 1 file");
    app.tap("no");
    sees(&app, "You declined\nNothing was saved.\n[Close]");
}

#[test]
fn a_sender_can_not_accept_for_the_other_side() {
    let mut app = sending(On::Computer, "laptop", "Home");
    app.tap("yes");
    sees(&app, "Waiting for Old laptop");
    app.tap("no");
    sees(&app, "Waiting for Old laptop");
    app.tap("stop");
    sees(&app, "Stopped\nNo files were saved.\n[Close][Try again*]");
    app.tap("stop");
    app.tap("retry");
    sees(&app, "Waiting for Old laptop");
    app.at(ms(1500));
    app.tap("stop");
    sees(&app, "Stopped");
}

#[test]
fn what_can_go_wrong() {
    let mut app = sending(On::Computer, "laptop", "Silent");
    assert_eq!(app.next(), Some(ms(7000)));
    app.at(ms(6999));
    sees(&app, "Waiting for Old laptop");
    app.at(ms(7000));
    sees(&app, "No answer\nNobody accepted in time.");

    let mut app = getting(On::Phone, "Silent");
    app.at(ms(7000));
    sees(&app, "You didn’t answer in time.");

    let mut app = sending(On::Computer, "laptop", "Breaks");
    app.at(ms(1500));
    app.at(ms(3400));
    sees(&app, "Sending");
    app.at(ms(3600));
    sees(&app, "It didn’t arrive\nThe connection broke. Move closer to the router and try again.");

    let mut app = getting(On::Computer, "Breaks");
    app.tap("yes");
    app.at(ms(3000));
    sees(&app, "The connection broke. Ask them");

    let mut app = sending(On::Computer, "laptop", "Full");
    app.at(ms(1500));
    sees(&app, "The other device is full.");

    let mut app = getting(On::Computer, "Full");
    app.tap("yes");
    sees(&app, "This device is full.");
}

#[test]
fn other_pages_stay_open_while_sending() {
    let mut app = sending(On::Computer, "laptop", "Home");
    app.tap("page:settings");
    sees(&app, "[Send (busy)][Received][Settings*]");
    app.tap("page:send");
    sees(&app, "[Send*]");
    app.tap("stop");
    app.tap("page:received");
    sees(&app, "[Send][Received*]");
}

#[test]
fn when_no_device_can_be_found() {
    let mut app = App::new(On::Computer);
    for (situation, text) in [
        (
            "Vpn",
            "A VPN is on\nIt hides this device. Turn it off, or use Tailscale on both devices.\n[Look again*]\n[Choose files]",
        ),
        ("Nobody", "No device found\nUse the same network, and turn on receiving on the other device.\n[Look again*]"),
        ("Offline", "No network\nConnect to Wi-Fi, a cable or Tailscale.\n[Open network settings*]"),
        ("Looking", "Looking for devices"),
    ] {
        app.tap("page:settings");
        app.tap(&format!("try:{situation}"));
        sees(&app, text);
    }
    misses(&app, "Choose files");
    app.tap("try:Nobody");
    app.tap("look");
    sees(&app, "Looking for devices");
    assert_eq!(app.next(), Some(ms(1500)));
    app.at(ms(1500));
    sees(&app, "No device found");
    app.tap("try:Offline");
    misses(&app, "Choose files");
    app.tap("network");
    sees(&app, "Pick a device");
}

#[test]
fn on_tailscale_only_your_own_devices_show() {
    let mut app = App::new(On::Computer);
    misses(&app, "Hidden");
    app.tap("try:Tailscale");
    sees(&app, "Pocket phone (New)\nOld laptop (Yours)\nHidden on your home network.");
    misses(&app, "Guest tablet");
    app.tap("look");
    misses(&app, "Hidden");
}

#[test]
fn receiving_can_be_turned_off() {
    let mut app = App::new(On::Phone);
    app.tap("page:settings");
    sees(&app, "[On*][Off]\nAlso when File-drop is closed or the phone is locked.");
    app.tap("receive:off");
    sees(&app, "[On][Off*]");
    app.tap("page:send");
    sees(&app, "- Receiving is off Nobody can send to you. [Turn on]");
    app.tap("receive:on");
    misses(&app, "Receiving is off");
}

#[test]
fn the_device_gets_another_name() {
    let mut app = App::new(On::Computer);
    app.tap("page:settings");
    typed(&mut app, "name", "  Studio  ");
    sees(&app, "Device name: Studio ");
    typed(&mut app, "name", &"é".repeat(30));
    sees(&app, &format!("Device name: {} ", "é".repeat(24)));
    typed(&mut app, "name", " ");
    sees(&app, "Device name: Desk computer ");
}

#[test]
fn a_typed_folder_has_to_exist() {
    let mut app = App::new(On::Computer);
    app.tap("page:settings");
    sees(&app, "Save files to: ~/Downloads \n[Choose folder]\n");
    typed(&mut app, "folder", "/media/usb-stick/");
    sees(&app, "Save files to: /media/usb-stick \n[Choose folder][Use Downloads]");
    typed(&mut app, "folder", "~/Nope");
    sees(
        &app,
        "Save files to: ~/Nope \nThere is no folder ~/Nope. Still saving to /media/usb-stick.\n[Choose folder][Use Downloads]",
    );
    app.tap("downloads");
    sees(&app, "Save files to: ~/Downloads \n[Choose folder]\n");
    typed(&mut app, "folder", "/");
    sees(&app, "There is no folder /.");
    typed(&mut app, "folder", "");
    sees(&app, "Save files to: ~/Downloads \n[Choose folder]\n");
}

#[test]
fn a_folder_is_chosen_step_by_step() {
    let mut app = App::new(On::Computer);
    app.tap("page:settings");
    typed(&mut app, "folder", "~/Nope");
    app.tap("folder");
    misses(&app, "Nope");
    sees(
        &app,
        "== Choose a folder\n~/Downloads\n- Up one folder  \n- No folders  \nNew folder:  [Create]\n[Cancel][Use this folder*]",
    );
    app.tap("up");
    sees(&app, "\n~\n- Documents  \n- Downloads  \n- Pictures  \n");
    misses(&app, "Up one folder");
    app.tap("into:~/Pictures");
    sees(&app, "- Up one folder  \n- Holidays  \n");
    app.tap("use");
    sees(&app, "Save files to: ~/Pictures");
    typed(&mut app, "folder", "/media/usb-stick");
    app.tap("folder");
    app.tap("up");
    sees(&app, "\n~\n");
    app.tap("leave");
    sees(&app, "Save files to: /media/usb-stick");
}

#[test]
fn a_new_folder_needs_a_good_name() {
    let mut app = App::new(On::Phone);
    app.tap("page:settings");
    sees(&app, "Save files to\n- Downloads  \n[Choose folder]\n");
    app.tap("folder");
    app.tap("up");
    sees(&app, "Phone storage\n");
    sees(&app, "[Use this folder off]");
    app.tap("create");
    sees(&app, "Type a name first.");
    for bad in ["a/b", ".."] {
        typed(&mut app, "new-folder", bad);
        app.tap("create");
        sees(&app, "Use a name without a /.");
    }
    typed(&mut app, "new-folder", "Pictures");
    app.tap("create");
    sees(&app, "New folder: Pictures [Create]\nThat folder already exists.");
    app.tap("into:Pictures");
    typed(&mut app, "new-folder", "Work");
    app.tap("create");
    sees(&app, "\nPictures/Work\n");
    app.tap("use");
    sees(&app, "- Pictures/Work");
}

#[test]
fn a_removed_device_is_new_again() {
    let mut app = App::new(On::Computer);
    app.tap("page:settings");
    sees(&app, "Your devices\n- Old laptop  [Remove]");
    app.tap("remove:laptop");
    sees(&app, "== Remove Old laptop?\nYou compare symbols again next time.\n[Cancel][Remove Old laptop*]");
    app.tap("leave");
    sees(&app, "- Old laptop");
    app.tap("remove:laptop");
    app.tap("forget:laptop");
    sees(&app, "Your devices\nNone yet");
    app.tap("page:send");
    sees(&app, "Old laptop (New)");
}

#[test]
fn a_file_dragged_onto_a_device_is_sent() {
    let mut app = App::new(On::Computer);
    let file = |name: &str| File { name: name.into(), bytes: 900_000, hue: None };
    app.dropped("laptop", vec![]);
    sees(&app, "Pick a device");
    app.dropped("laptop", vec![file("Real one.pdf")]);
    sees(&app, "Waiting for Old laptop\n- Real one.pdf 900 KB");
    app.dropped("phone", vec![file("Another.pdf")]);
    sees(&app, "Waiting for Old laptop\n- Real one.pdf");
}

#[test]
fn only_settings_and_transfers_are_narrow() {
    let mut app = App::new(On::Computer);
    assert!(!app.screen().narrow);
    app.tap("try:get");
    assert!(app.screen().narrow);
    app.tap("page:received");
    assert!(!app.screen().narrow);
    app.tap("page:settings");
    assert!(app.screen().narrow);
}

#[test]
fn many_files_are_summed_up() {
    let mut app = App::new(On::Phone);
    app.tap("to:laptop");
    for file in &made_up::files(On::Phone)[..5] {
        app.tap(&format!("file:{}", file.name));
    }
    app.tap("picked");
    sees(&app, "- Tram stop.jpg 2.8 MB \n- and 2 more");
}

#[test]
fn a_received_file_opens() {
    let mut app = App::new(On::Phone);
    app.tap("open:Bus timetable.pdf");
    sees(&app, "== Bus timetable.pdf\nThis file is made up.\n[Close]");
}

#[test]
fn starting_again_forgets_everything() {
    let mut app = sending(On::Phone, "laptop", "Tailscale");
    app.at(ms(100));
    app.tap("try:again");
    assert_eq!(seen(&app), seen(&App::new(On::Phone)));
    // The clock goes on: looking again ends after 1.5 seconds from now, not from the start.
    app.tap("look");
    assert_eq!(app.next(), Some(ms(1600)));
}

#[test]
fn symbols_are_four_different_ones() {
    let mut kinds = std::collections::HashSet::new();
    for n in 0..200 {
        let mut app = App::new(On::Phone);
        app.at(Duration::from_micros(n * 7919));
        app.tap("try:get");
        let Part::Symbols(four) = app.screen().body[1].clone() else { panic!() };
        assert_eq!(four.iter().collect::<std::collections::HashSet<_>>().len(), 4);
        kinds.insert(four);
    }
    assert!(kinds.len() > 100);
}

#[test]
fn sizes_in_words() {
    let sizes = [0, 999_000, 1_000_000, 9_940_000, 10_000_000, 142_000_000, 1_500_000_000].map(size);
    assert_eq!(sizes, ["0 KB", "999 KB", "1.0 MB", "9.9 MB", "10 MB", "142 MB", "1.5 GB"]);
}

#[test]
fn files_can_come_first_and_the_device_after() {
    let mut app = App::new(On::Computer);
    app.tap("choose");
    app.tap("file:Holiday plan.pdf");
    app.tap("picked");
    app.tap("to:laptop");
    sees(&app, "Waiting for Old laptop\n- Holiday plan.pdf");
}

#[test]
fn a_device_that_never_answered_is_still_new() {
    let mut app = sending(On::Computer, "phone", "Silent");
    app.tap("match");
    app.at(ms(7000));
    sees(&app, "No answer");
    app.tap("done");
    app.tap("unpick");
    sees(&app, "Pocket phone (New)");
}

#[test]
fn looking_again_takes_a_moment() {
    let mut app = App::new(On::Computer);
    app.tap("try:Nobody");
    app.tap("look");
    let end = app.next().unwrap();
    app.at(end - ms(1));
    misses(&app, "No device found");
    app.at(end);
    sees(&app, "No device found");
    assert_eq!(app.next(), None);
}

#[test]
fn a_dialog_can_be_left() {
    let mut app = App::new(On::Computer);
    app.tap("choose");
    sees(&app, "== Choose files");
    app.tap("leave");
    misses(&app, "==");
}

#[test]
fn choosing_files_is_only_offered_when_it_helps() {
    let mut app = App::new(On::Computer);
    app.tap("page:received");
    misses(&app, "[Choose files]");
    let app = sending(On::Computer, "laptop", "Home");
    misses(&app, "[Change]");
    let mut app = App::new(On::Computer);
    app.tap("try:Offline");
    misses(&app, "[Choose files]");
}

#[test]
fn an_empty_folder_says_so() {
    let mut app = App::new(On::Computer);
    app.tap("folder");
    sees(&app, "- No folders");
    app.tap("up");
    misses(&app, "- No folders");
    let mut app = App::new(On::Phone);
    app.tap("folder");
    app.tap("up");
    misses(&app, "- No folders");
}

#[test]
fn a_finished_transfer_can_not_be_stopped() {
    let mut app = getting(On::Computer, "Home");
    app.tap("no");
    app.tap("stop");
    sees(&app, "You declined");
}

#[test]
fn only_a_transfer_has_progress() {
    assert_eq!(App::new(On::Computer).screen().progress(), None);
    let mut app = sending(On::Computer, "laptop", "Home");
    app.at(ms(1500));
    let screen = app.screen();
    assert_eq!(screen.progress(), Some((0, "0 KB of 7.7 MB")));
    app.at(ms(3000));
    assert_ne!(app.screen(), screen);
    assert_eq!(app.screen().resting(), screen.resting());
}

#[test]
fn three_files_need_no_summing_up() {
    let mut app = App::new(On::Phone);
    app.tap("to:laptop");
    for file in &made_up::files(On::Phone)[..3] {
        app.tap(&format!("file:{}", file.name));
    }
    app.tap("picked");
    misses(&app, "more");
}

#[test]
fn what_is_being_typed_survives_until_the_next_tap() {
    let mut app = sending(On::Computer, "laptop", "Home");
    app.tap("page:settings");
    app.typing("name", "Kitchen ");
    app.at(ms(1500));
    app.at(ms(9000));
    sees(&app, "Device name: Kitchen  \n");
    app.tap("receive:off");
    sees(&app, "Device name: Kitchen \n");
    app.typing("folder", "~/Nope");
    misses(&app, "There is no folder");
    app.enter();
    sees(&app, "There is no folder ~/Nope.");
}

#[test]
fn a_button_beats_the_folder_that_was_typed_before_it() {
    let mut app = App::new(On::Computer);
    app.tap("page:settings");
    app.typing("folder", "~/Pictures");
    app.tap("downloads");
    app.enter();
    sees(&app, "Save files to: ~/Downloads ");
    app.typing("folder", "~/Nope");
    app.tap("folder");
    app.tap("up");
    app.tap("into:~/Documents");
    app.tap("use");
    sees(&app, "Save files to: ~/Documents ");
    misses(&app, "There is no folder");
}

#[test]
fn a_device_removed_during_a_transfer_stays_removed() {
    let mut app = sending(On::Computer, "laptop", "Home");
    app.at(ms(1500));
    app.tap("page:settings");
    app.tap("remove:laptop");
    app.tap("forget:laptop");
    app.at(ms(9000));
    misses(&app, "Old laptop");
    app.tap("page:send");
    sees(&app, "Sent to Old laptop");
    app.tap("done");
    sees(&app, "Old laptop (New)");
}

#[test]
fn removing_another_device_changes_nothing_for_this_transfer() {
    let mut app = sending(On::Computer, "phone", "Home");
    app.tap("match");
    app.tap("forget:laptop");
    app.at(ms(1500));
    sees(&app, "Waiting for Pocket phone");
    app.tap("stop");
    app.tap("done");
    app.tap("unpick");
    sees(&app, "Pocket phone (Yours)");
    sees(&app, "Old laptop (New)");
}

#[test]
fn received_files_stay_in_the_folder_they_were_accepted_for() {
    let mut app = getting(On::Computer, "Home");
    app.tap("yes");
    app.tap("page:settings");
    typed(&mut app, "folder", "~/Pictures");
    app.at(ms(9000));
    app.tap("page:send");
    sees(&app, "Saved to ~/Downloads.");
}

#[test]
fn dragged_files_can_be_changed_too() {
    let mut app = App::new(On::Computer);
    app.dropped("laptop", vec![File { name: "Report.pdf".into(), bytes: 5000, hue: None }]);
    app.tap("stop");
    app.tap("done");
    app.tap("choose");
    sees(&app, "== Choose files\n- Report.pdf 5 KB Chosen");
    app.tap("file:Holiday plan.pdf");
    app.tap("picked");
    sees(&app, "2 files");
    app.tap("choose");
    app.tap("file:Report.pdf");
    app.tap("picked");
    sees(&app, "Holiday plan.pdf1.3 MB");
}

#[test]
fn a_folder_that_was_made_before_the_window_opened_is_known() {
    let mut engine = MadeUp::new(On::Computer);
    engine.tell(Command::Folder("~/Made earlier".into()));
    let mut app = App::with(On::Computer, Box::new(engine));
    app.tap("page:settings");
    app.typing("folder", "~/Made earlier");
    app.enter();
    assert_eq!(app.missing, None);
    assert_eq!(app.state().folder, "~/Made earlier");
}

#[test]
fn nothing_goes_to_a_device_that_is_gone() {
    let mut app = App::new(On::Computer);
    app.dropped("laptop", vec![]);
    assert_eq!(app.state().transfer, None);
    app.picked = made_up::files(On::Computer);
    app.tap("page:settings");
    app.tap("try:Offline");
    app.tap("page:settings");
    app.send("laptop");
    assert_eq!(app.state().transfer, None);
    assert!(app.page == Page::Settings, "the page stays where it was");
}

#[test]
fn the_situation_that_is_on_is_the_marked_one() {
    let mut app = App::new(On::Computer);
    app.tap("try:Full");
    app.tap("page:settings");
    let marked: Vec<_> = app
        .screen()
        .body
        .iter()
        .flat_map(|p| if let Part::Group(all) = p { all.clone() } else { vec![] })
        .flat_map(|p| if let Part::List(rows) = p { rows } else { vec![] })
        .filter(|r| r.chosen)
        .filter_map(|r| r.act)
        .collect();
    assert_eq!(marked, ["try:Full"]);
}
