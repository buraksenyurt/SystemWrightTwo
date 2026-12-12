//! The chapter stopwatch: how long the player has worked on an attempt.
//!
//! It counts only while the chapter is on screen, unsolved and not handed
//! to the robot, so leaving for another screen pauses it and coming back
//! resumes it. Each chapter keeps the stopwatch of its current attempt in
//! `localStorage` (see [`storage`](crate::storage)); a new attempt starts
//! from zero. Time is measured on the wall clock, never by counting ticks,
//! so a slow or throttled timer cannot make it drift.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// The stopwatch of one attempt.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Stopwatch {
    /// The attempt it measures.
    pub attempt: u32,
    /// Milliseconds counted in earlier runs.
    elapsed_ms: u64,
    /// The attempt already had moves when the stopwatch first saw it
    /// (a save from before the stopwatch existed), so the time is too short.
    pub partial: bool,
    /// Wall-clock time (ms) the current run started; `None` when paused.
    #[serde(skip)]
    running_since: Option<f64>,
}

impl Stopwatch {
    /// A paused stopwatch at zero for `attempt`.
    pub fn new(attempt: u32) -> Self {
        Self {
            attempt,
            ..Self::default()
        }
    }

    /// The stored stopwatch if it measures `attempt`, otherwise a new one.
    /// `started` says whether the attempt already has moves: then a new
    /// stopwatch missed part of it and is marked partial.
    pub fn resume(saved: Option<Self>, attempt: u32, started: bool) -> Self {
        match saved {
            Some(saved) if saved.attempt == attempt => Self {
                running_since: None,
                ..saved
            },
            _ => Self {
                partial: started,
                ..Self::new(attempt)
            },
        }
    }

    /// Starts counting at `now`; does nothing if already running.
    pub fn start(&mut self, now: f64) {
        self.running_since.get_or_insert(now);
    }

    /// Stops counting at `now`, keeping the time so far.
    pub fn stop(&mut self, now: f64) {
        self.elapsed_ms = self.elapsed_ms(now);
        self.running_since = None;
    }

    /// Whether it is counting.
    pub fn is_running(&self) -> bool {
        self.running_since.is_some()
    }

    /// Milliseconds counted up to `now`. A clock that went backwards
    /// counts as no time.
    pub fn elapsed_ms(&self, now: f64) -> u64 {
        let current = self
            .running_since
            .map_or(0.0, |since| (now - since).max(0.0));
        // Whole milliseconds; a run longer than u64 milliseconds is not a concern.
        self.elapsed_ms + current as u64
    }

    /// Whole seconds counted up to `now`.
    pub fn elapsed_secs(&self, now: f64) -> u64 {
        self.elapsed_ms(now) / 1000
    }
}

/// Every chapter's stopwatch, by chapter id, as stored.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Stopwatches(BTreeMap<String, Stopwatch>);

impl Stopwatches {
    /// Reads stored stopwatches; anything unreadable gives none.
    pub fn from_json(json: &str) -> Self {
        serde_json::from_str(json).unwrap_or_default()
    }

    /// The stopwatches as JSON.
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("stopwatches always serialize")
    }

    /// The stopwatch of chapter `id`.
    pub fn get(&self, id: &str) -> Option<Stopwatch> {
        self.0.get(id).copied()
    }

    /// Replaces the stopwatch of chapter `id`. The stored copy is paused
    /// at `now`, so it never holds a run that started in another session.
    pub fn put(&mut self, id: &str, stopwatch: Stopwatch, now: f64) {
        let mut stored = stopwatch;
        stored.stop(now);
        self.0.insert(id.to_owned(), stored);
    }
}

/// Seconds as the header shows them: `mm:ss`, or `hh:mm:ss` from one hour.
pub fn clock(seconds: u64) -> String {
    let (hours, minutes, seconds) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if hours > 0 {
        format!("{hours:02}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes:02}:{seconds:02}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_only_while_running() {
        let mut watch = Stopwatch::new(1);
        assert_eq!(watch.elapsed_ms(5_000.0), 0);
        watch.start(1_000.0);
        assert_eq!(watch.elapsed_ms(3_500.0), 2_500);
        watch.stop(4_000.0);
        assert_eq!(watch.elapsed_ms(60_000.0), 3_000);
        watch.start(10_000.0);
        assert_eq!(watch.elapsed_secs(12_999.0), 5);
    }

    #[test]
    fn starting_twice_keeps_the_first_start() {
        let mut watch = Stopwatch::new(1);
        watch.start(1_000.0);
        watch.start(9_000.0);
        assert_eq!(watch.elapsed_ms(10_000.0), 9_000);
    }

    #[test]
    fn a_clock_going_backwards_adds_nothing() {
        let mut watch = Stopwatch::new(1);
        watch.start(10_000.0);
        assert_eq!(watch.elapsed_ms(5_000.0), 0);
    }

    #[test]
    fn resumes_the_same_attempt_and_resets_for_a_new_one() {
        let mut saved = Stopwatch::new(2);
        saved.start(0.0);
        saved.stop(42_000.0);

        let same = Stopwatch::resume(Some(saved), 2, true);
        assert_eq!(same.elapsed_secs(0.0), 42);
        assert!(!same.is_running());
        assert!(!same.partial);

        let next = Stopwatch::resume(Some(saved), 3, false);
        assert_eq!(next, Stopwatch::new(3));
    }

    #[test]
    fn an_attempt_with_moves_but_no_stopwatch_is_partial() {
        assert!(Stopwatch::resume(None, 1, true).partial);
        assert!(!Stopwatch::resume(None, 1, false).partial);
    }

    #[test]
    fn stores_paused_and_reads_back() {
        let mut watch = Stopwatch::new(1);
        watch.start(1_000.0);
        let mut all = Stopwatches::default();
        all.put("ticket-launch", watch, 4_000.0);
        let read = Stopwatches::from_json(&all.to_json());
        let stored = read.get("ticket-launch").expect("stored");
        assert!(!stored.is_running());
        assert_eq!(stored.elapsed_ms(99_000.0), 3_000);
        assert_eq!(read.get("other"), None);
    }

    #[test]
    fn unreadable_storage_gives_nothing() {
        assert_eq!(Stopwatches::from_json("not json"), Stopwatches::default());
        assert_eq!(
            Stopwatches::from_json(r#"{"a":{"attempt":1}}"#).get("a"),
            Some(Stopwatch::new(1))
        );
    }

    #[test]
    fn formats_minutes_and_hours() {
        assert_eq!(clock(0), "00:00");
        assert_eq!(clock(59), "00:59");
        assert_eq!(clock(192), "03:12");
        assert_eq!(clock(3_599), "59:59");
        assert_eq!(clock(3_600), "01:00:00");
        assert_eq!(clock(37_384), "10:23:04");
    }
}
