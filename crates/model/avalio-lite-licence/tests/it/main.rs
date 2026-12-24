/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/07 20:25:35.257330
+ Revised: 	2026/12/24 23:02:21.112089
*/

//! The licence logic: what the licence screen says for each answer of the Clavren client, when it
//! asks for a key, the build's own settings (server, embedded token keys), the warnings while the
//! app runs, and the daily check.

use std::sync::mpsc;
use std::time::{Duration, Instant};

use avalio_lite_licence::test_support::{FakeLicence, Mode, days, local_day};
use avalio_lite_licence::{
    Notice, Reminder, SERVER, SUPPORT_EMAIL, Standing, TOKEN_KEYS, asks_for_key, can_check_again,
    leaves_the_licence_as_it_was, notice_for, notice_for_failure, reminder, standing,
};
use avalio_lite_ui_texts::{LANGUAGES, Language, licence_notice, licence_reminder};
use clavren_client::store::StoreError;
use clavren_client::{Background, Outcome, Temporary, trusted_keys};
use jiff::{SignedDuration, Timestamp};

fn licensed() -> Outcome {
    Outcome::Licensed {
        licence_expires_at: None,
        offline_until: Timestamp::from_second(1_800_000_000).unwrap(),
        test: false,
    }
}

#[test]
fn a_valid_licence_shows_no_notice() {
    assert_eq!(notice_for(&licensed()), None);
}

#[test]
fn every_refusal_has_its_notice() {
    let cases = [
        (Outcome::NeedsActivation, Notice::AskForKey),
        (Outcome::InvalidKey, Notice::InvalidKey),
        (Outcome::AlreadyActivatedElsewhere, Notice::InUseElsewhere),
        (Outcome::Revoked, Notice::Revoked),
        (Outcome::Expired { at: None }, Notice::Expired(None)),
        (Outcome::ProductUnavailable, Notice::Withdrawn),
        (Outcome::NeedsCheck, Notice::NeedsInternet),
        (Outcome::RateLimited { retry_after: Duration::from_secs(120) }, Notice::Wait { minutes: 2 }),
        (Outcome::Unreachable, Notice::Unreachable),
        (Outcome::ApplicationPending, Notice::AskForKey),
        (Outcome::ApplicationRejected { reason: None }, Notice::AskForKey),
        (Outcome::PurchasePending, Notice::AskForKey),
        (Outcome::PurchaseEnded, Notice::AskForKey),
    ];
    for (outcome, notice) in cases {
        assert_eq!(notice_for(&outcome), Some(notice), "{outcome:?}");
    }
}

#[test]
fn a_licence_ending_past_the_year_9999_still_names_a_day() {
    let Some(Notice::Expired(Some(day))) = notice_for(&Outcome::Expired { at: Some(Timestamp::MAX) }) else {
        panic!("an ended licence")
    };
    assert!(day.year() >= 9999, "held at the end of the range: {day}");
}

/// 30 June 2027 as each language writes it.
fn last_of_june(language: Language) -> &'static str {
    match language {
        Language::English => "30 June 2027",
        Language::German | Language::Russian => "30.06.2027",
        Language::Chinese => "2027-06-30",
        Language::Basque => "2027/06/30",
        _ => "30/06/2027",
    }
}

#[test]
fn an_ended_licence_names_its_local_day() {
    let at: Timestamp = "2027-06-30T12:00:00Z".parse().unwrap();
    assert_eq!(notice_for(&Outcome::Expired { at: Some(at) }), Some(Notice::Expired(Some(local_day(at)))));
}

#[test]
fn waits_round_up_to_whole_minutes_and_never_to_zero() {
    let wait = |seconds| notice_for(&Outcome::RateLimited { retry_after: Duration::from_secs(seconds) });
    assert_eq!(wait(0), Some(Notice::Wait { minutes: 1 }));
    assert_eq!(wait(59), Some(Notice::Wait { minutes: 1 }));
    assert_eq!(wait(60), Some(Notice::Wait { minutes: 1 }));
    assert_eq!(wait(61), Some(Notice::Wait { minutes: 2 }));
}

#[test]
fn a_check_that_could_not_decide_has_its_notice() {
    assert_eq!(notice_for_failure(&Temporary::Unreachable("refused".into())), Notice::Unreachable);
    assert_eq!(notice_for_failure(&Temporary::Server("HTTP 502".into())), Notice::Unreachable);
    assert_eq!(notice_for_failure(&Temporary::RateLimited(Duration::from_secs(300))), Notice::Wait { minutes: 5 });
    let storage = Temporary::Storage(StoreError::Corrupt);
    assert_eq!(notice_for_failure(&storage), Notice::NotSaved, "the reason goes to the log, not the screen");
}

#[test]
fn the_screen_asks_for_a_key_offers_to_check_again_or_both() {
    let cases = [
        (Outcome::NeedsActivation, (true, false)),
        // a revoked activation is cleared, so only a new key can go in
        (Outcome::Revoked, (true, false)),
        // the licence may have been extended, or a new key sent
        (Outcome::Expired { at: None }, (true, true)),
        (Outcome::ProductUnavailable, (true, true)),
        (Outcome::NeedsCheck, (false, true)),
    ];
    for (outcome, expected) in cases {
        assert_eq!((asks_for_key(&outcome), can_check_again(&outcome)), expected, "{outcome:?}");
    }
}

#[test]
fn only_answers_about_this_computers_licence_can_lock_it() {
    let others = [
        Outcome::Unreachable,
        Outcome::RateLimited { retry_after: Duration::from_secs(60) },
        Outcome::InvalidKey,
        Outcome::AlreadyActivatedElsewhere,
    ];
    assert!(others.iter().all(leaves_the_licence_as_it_was));
    let final_ones =
        [Outcome::Revoked, Outcome::Expired { at: None }, Outcome::ProductUnavailable, Outcome::NeedsCheck];
    assert!(!final_ones.iter().any(leaves_the_licence_as_it_was));
}

#[test]
fn the_embedded_token_keys_parse() {
    let keys = trusted_keys(TOKEN_KEYS).expect("valid keys");
    assert_eq!(keys.len(), TOKEN_KEYS.len());
    assert!(keys.contains_key("v1"));
}

#[test]
fn the_server_is_reached_over_https() {
    assert!(SERVER.starts_with("https://"), "{SERVER}");
}

#[test]
fn notices_that_need_help_name_the_support_email_in_every_language() {
    let help = [
        Notice::InUseElsewhere,
        Notice::Revoked,
        Notice::Expired(None),
        Notice::Expired(Some(jiff::civil::date(2027, 6, 30))),
        Notice::Withdrawn,
    ];
    for language in LANGUAGES {
        for notice in &help {
            assert!(licence_notice(language, notice).contains(SUPPORT_EMAIL), "{language:?} {notice:?}");
        }
    }
}

#[test]
fn an_ended_licence_shows_its_day_as_the_language_writes_it() {
    let notice = Notice::Expired(Some(jiff::civil::date(2027, 6, 30)));
    for language in LANGUAGES {
        assert!(licence_notice(language, &notice).contains(last_of_june(language)), "{language:?}");
    }
    assert!(!licence_notice(Language::English, &Notice::Expired(None)).contains("2027"));
}

#[test]
fn every_notice_is_worded_in_every_language() {
    let all = [
        Notice::AskForKey,
        Notice::InvalidKey,
        Notice::InUseElsewhere,
        Notice::Revoked,
        Notice::Expired(None),
        Notice::Withdrawn,
        Notice::NeedsInternet,
        Notice::Wait { minutes: 3 },
        Notice::Unreachable,
        Notice::NotSaved,
    ];
    for notice in &all {
        let english = licence_notice(Language::English, notice);
        let galician = licence_notice(Language::Galician, notice);
        assert!(!english.is_empty() && !galician.is_empty(), "{notice:?}");
        assert_ne!(english, galician, "{notice:?} is translated");
    }
    assert!(licence_notice(Language::English, &Notice::Wait { minutes: 3 }).contains('3'));
    assert!(licence_notice(Language::Galician, &Notice::NotSaved).contains("rexistro"), "points at the log");
}

// ---------------------------------------------------------------------------------------------
// While the app runs: the sheet's warnings, the Settings card, the daily check

fn licensed_until(offline_days: i64, licence_days: Option<i64>, now: Timestamp) -> Outcome {
    Outcome::Licensed {
        licence_expires_at: licence_days.map(|count| now + days(count)),
        offline_until: now + days(offline_days),
        test: false,
    }
}

#[test]
fn the_connect_warning_starts_five_days_before_the_token_runs_out() {
    let now: Timestamp = "2027-03-01T09:00:00Z".parse().unwrap();
    assert_eq!(reminder(&licensed_until(6, None, now), now), None);
    assert_eq!(reminder(&licensed_until(5, None, now), now), None);
    let close = licensed_until(4, None, now);
    assert_eq!(reminder(&close, now), Some(Reminder::ConnectBy(local_day(now + days(4)))));
}

#[test]
fn the_ending_warning_starts_fourteen_days_before_the_licence_ends() {
    let now: Timestamp = "2027-03-01T09:00:00Z".parse().unwrap();
    assert_eq!(reminder(&licensed_until(30, Some(15), now), now), None);
    assert_eq!(reminder(&licensed_until(30, Some(14), now), now), None);
    let ending = licensed_until(13, Some(13), now);
    assert_eq!(reminder(&ending, now), Some(Reminder::EndsOn(local_day(now + days(13)))));
}

#[test]
fn a_licence_already_ended_is_not_announced_as_ending() {
    let now: Timestamp = "2027-03-01T09:00:00Z".parse().unwrap();
    assert_eq!(reminder(&licensed_until(30, Some(-1), now), now), None);
    assert_eq!(reminder(&licensed_until(30, Some(0), now), now), None, "the moment it ends");
    let close = licensed_until(4, Some(-1), now);
    assert_eq!(reminder(&close, now), Some(Reminder::ConnectBy(local_day(now + days(4)))));
}

#[test]
fn an_ending_licence_wins_over_going_offline() {
    let now: Timestamp = "2027-03-01T09:00:00Z".parse().unwrap();
    let both = licensed_until(3, Some(3), now);
    assert_eq!(reminder(&both, now), Some(Reminder::EndsOn(local_day(now + days(3)))));
}

#[test]
fn a_permanent_licence_never_warns_of_its_end_and_refusals_warn_of_nothing() {
    let now: Timestamp = "2027-03-01T09:00:00Z".parse().unwrap();
    assert_eq!(reminder(&licensed_until(20, None, now), now), None);
    assert_eq!(reminder(&Outcome::Revoked, now), None);
    assert_eq!(reminder(&Outcome::NeedsCheck, now), None);
}

#[test]
fn the_card_shows_how_long_the_licence_lasts() {
    let now: Timestamp = "2027-03-01T09:00:00Z".parse().unwrap();
    let permanent = standing(&licensed_until(30, None, now)).unwrap();
    assert_eq!(permanent, Standing { ends_on: None, offline_until: local_day(now + days(30)) });
    let term = standing(&licensed_until(30, Some(90), now)).unwrap();
    assert_eq!(term.ends_on, Some(local_day(now + days(90))));
    assert_eq!(standing(&Outcome::NeedsActivation), None);
}

#[test]
fn the_warnings_are_worded_in_every_language() {
    let day = jiff::civil::date(2027, 6, 30);
    for language in LANGUAGES {
        assert!(licence_reminder(language, Reminder::ConnectBy(day)).contains(last_of_june(language)));
        let ends = licence_reminder(language, Reminder::EndsOn(day));
        assert!(ends.contains(last_of_june(language)) && ends.contains(SUPPORT_EMAIL), "{ends}");
    }
    assert_ne!(
        licence_reminder(Language::English, Reminder::ConnectBy(day)),
        licence_reminder(Language::Galician, Reminder::ConnectBy(day))
    );
}

#[test]
fn a_daily_check_that_cannot_reach_the_server_reports_nothing() {
    let computer = FakeLicence::activated();
    let client = computer.client_checking_every(Duration::from_millis(10));
    let (sender, received) = mpsc::channel();
    let checks = Background::spawn(client, move |outcome| sender.send(outcome).unwrap()).unwrap();
    computer.server.set_mode(Mode::Offline);
    computer.advance(SignedDuration::from_hours(25));
    assert!(received.recv_timeout(Duration::from_millis(500)).is_err(), "nothing changes while the token holds");
    assert!(computer.server.calls.load(std::sync::atomic::Ordering::SeqCst) > 1, "it did try");
    checks.stop();
}

#[test]
fn the_daily_check_reports_a_revocation_once_and_stops_promptly() {
    let computer = FakeLicence::activated();
    let client = computer.client_checking_every(Duration::from_millis(10));
    let (sender, received) = mpsc::channel();
    let checks = Background::spawn(client, move |outcome| sender.send(outcome).unwrap()).unwrap();

    computer.server.set_mode(Mode::Refuse("licence_revoked", 403));
    computer.advance(SignedDuration::from_hours(25));
    let reported = received.recv_timeout(Duration::from_secs(5)).expect("the revocation is reported");
    assert_eq!(reported, Outcome::Revoked);
    computer.advance(SignedDuration::from_hours(25));
    assert!(received.recv_timeout(Duration::from_millis(300)).is_err(), "reported once");
    checks.stop();

    // between two checks an hour apart, stopping doesn't wait for the next; the limit is wide, since a
    // busy machine only wakes the thread late
    let waiting = Background::spawn(computer.client_checking_every(Duration::from_secs(3600)), |_| {}).unwrap();
    let started = Instant::now();
    waiting.stop();
    assert!(started.elapsed() < Duration::from_secs(60), "stopping took {:?}", started.elapsed());
}

// ---------------------------------------------------------------------------------------------
// The real server (online; run with `cargo test --test licence -- --ignored`)

/// The build's server, product and keys, with nothing saved on this computer.
#[test]
#[ignore = "goes online to clavren.breren.com"]
fn the_real_server_knows_the_product_and_refuses_an_unknown_key() {
    use clavren_client::clock::SystemClock;
    use clavren_client::store::MemoryStore;
    use clavren_client::transport::HttpTransport;
    use clavren_client::{Client, Config};

    let keys = trusted_keys(TOKEN_KEYS).unwrap();
    let config = Config::new(avalio_lite_licence::PRODUCT, keys, env!("CARGO_PKG_VERSION"));
    let client = Client::new(
        config,
        Box::new(MemoryStore::default()),
        Box::new(HttpTransport::new(SERVER)),
        Box::new(SystemClock),
    );
    // well formed, so the server answers it: unknown, not a withdrawn product
    assert_eq!(client.activate("BRN-0000-0000-0000-0000").unwrap(), Outcome::InvalidKey);
}
