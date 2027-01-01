//! What the lead asks, in which order, and how it ends, on a reader in memory.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod support;

use inkswitch_core::backup::CheckedBackup;
use inkswitch_core::lead::{Answer, Ask, Found, Job, Lead, Led, Look, Looked, Place, State, Stopped, Why, Work, PIECE};
use inkswitch_core::steps::{Part, Steps};
use inkswitch_core::update;
use support::made::{after, backup, built, installed, newer};
use support::profile;

const OURS: &str = "the reader of the backup";

/// A reader that answers. Each question is kept as text.
struct Chip {
    address: &'static str,
    flash: Vec<u8>,
    asked: Vec<String>,
}

impl Chip {
    fn new(flash: &[u8]) -> Self {
        Self { address: OURS, flash: flash.to_vec(), asked: Vec::new() }
    }

    fn answer(&mut self, ask: Ask) -> Answer {
        let place = |offset: u32, length: usize| offset as usize..offset as usize + length;
        let (said, answer) = match ask {
            Ask::Address => ("address".to_owned(), Answer::Address(self.address.to_owned())),
            Ask::Compare { offset, bytes } => {
                let same = self.flash[place(offset, bytes.len())] == *bytes;
                (format!("compare {offset:#x} {:#x} {same}", bytes.len()), Answer::Holds(same))
            }
            Ask::Read(range) => {
                let bytes = self.flash[place(range.offset(), range.length() as usize)].to_vec();
                (format!("read {:#x} {:#x}", range.offset(), range.length()), Answer::Bytes(bytes))
            }
            Ask::Ready => ("ready".to_owned(), Answer::Done),
            Ask::Write { offset, bytes } => {
                self.flash[place(offset, bytes.len())].copy_from_slice(bytes);
                (format!("write {offset:#x} {:#x}", bytes.len()), Answer::Done)
            }
        };
        self.asked.push(said);
        answer
    }

    fn writes(&self) -> usize {
        self.asked.iter().filter(|a| a.starts_with("write")).count()
    }
}

/// An update of both parts: the menu app, then the loader.
struct Made {
    backup: CheckedBackup,
    before: Vec<u8>,
    steps: Steps,
}

impl Made {
    fn new() -> Self {
        Self::of(installed([true, true], 0).1)
    }

    fn of(before: Vec<u8>) -> Self {
        let backup = backup(&before);
        let steps = update::plan(&profile(), &backup, &newer(), "").unwrap().steps;
        Self { backup, before, steps }
    }

    fn job(&self) -> Job<'_> {
        Job { address: OURS, work: Work::List(self.backup.before(), &self.steps) }
    }

    fn after(&self) -> Vec<u8> {
        after(&self.before, self.steps.writes("yes").unwrap())
    }
}

fn look(job: &Job, chip: &mut Chip) -> Result<Found, Why> {
    let (mut look, mut answer) = (Look::default(), Answer::Begin);
    loop {
        match look.next(job, answer) {
            Looked::Ask(ask) => answer = chip.answer(ask),
            Looked::Found(found) => return Ok(found),
            Looked::No(why) => return Err(why),
        }
    }
}

/// `instead` may give another answer to the question with this number, from 0 on, after the chip did what was asked.
fn lead(job: &Job, chip: &mut Chip, found: &Found, instead: impl Fn(usize) -> Option<Answer>) -> Result<(), Stopped> {
    let (mut lead, mut answer) = (Lead::new(found, "yes").unwrap(), Answer::Begin);
    for number in 0.. {
        match lead.next(job, answer) {
            Led::Ask(ask) => {
                let given = chip.answer(ask);
                answer = instead(number).unwrap_or(given);
            }
            Led::Done => {
                assert_eq!(lead.next(job, failed()), Led::Done);
                return Ok(());
            }
            Led::Stopped(stopped) => {
                // The end stays the end, and nothing more is asked. It still says what the reader does.
                for late in [Answer::Done, Answer::Begin, Answer::Holds(true), failed()] {
                    assert_eq!(lead.next(job, late), Led::Stopped(stopped.clone()));
                }
                assert_eq!(lead.place(job), None);
                return Err(stopped);
            }
        }
    }
    unreachable!()
}

fn failed() -> Answer {
    Answer::Failed("the cable is out".to_owned())
}

#[test]
fn it_looks_twice_and_then_compares_each_write() {
    let made = Made::new();
    let mut chip = Chip::new(&made.before);
    let found = look(&made.job(), &mut chip).unwrap();
    assert_eq!(found.begin, 0);
    let looked = std::mem::take(&mut chip.asked);
    assert_eq!(looked, ["address", "compare 0x0 0x9000 true", "compare 0xf50000 0x7e000 true"]);

    lead(&made.job(), &mut chip, &found, |_| None).unwrap();
    assert_eq!(chip.asked[..3], looked);
    let rest: Vec<&str> = chip.asked[3..].iter().map(|a| a.split(" 0x").next().unwrap()).collect();
    assert_eq!(rest, ["ready", "write", "compare", "write", "compare"]);
    assert!(chip.flash == made.after());
}

#[test]
fn there_is_no_lead_without_the_yes() {
    let found = Found { begin: 0, flash: Vec::new() };
    for typed in ["", "y", "no", "yes please", "\n"] {
        assert!(Lead::new(&found, typed).is_none(), "{typed:?}");
    }
    assert!(Lead::new(&found, " YES\n").is_some());
}

/// Each question of a whole run fails in turn, or gets an answer that does not fit it.
#[test]
fn an_answer_that_fails_ends_it() {
    let made = Made::new();
    let mut whole = Chip::new(&made.before);
    let found = look(&made.job(), &mut whole).unwrap();
    whole.asked.clear();
    lead(&made.job(), &mut whole, &found, |_| None).unwrap();

    for number in 0..whole.asked.len() {
        for wrong in [failed, || Answer::Begin] {
            let mut chip = Chip::new(&made.before);
            let stopped = lead(&made.job(), &mut chip, &found, |n| (n == number).then(wrong)).unwrap_err();
            assert_eq!(chip.asked, whole.asked[..=number], "nothing is asked after it, and no write twice");
            let state = match number {
                0..=3 => State::Untouched,
                4 | 5 => State::Starts,
                _ => State::MayNotStart,
            };
            let part = [Part::Menu, Part::Loader];
            let at = number.checked_sub(4).map(|n| Place { part: Some(part[n / 2]), number: n / 2 + 1, of: 2 });
            assert_eq!((stopped.state, stopped.at), (state, at), "{number}");
            assert_eq!(stopped.at.is_some_and(|at| at.is_last()), number >= 6);
            assert!(matches!(stopped.why, Why::Failed(_)));
        }
    }
}

#[test]
fn a_look_that_fails_gives_nothing_to_begin_with() {
    let made = Made::new();
    for number in 0..3 {
        let (mut look, mut answer, mut chip) = (Look::default(), Answer::Begin, Chip::new(&made.before));
        for _ in 0..number {
            let Looked::Ask(ask) = look.next(&made.job(), answer) else { panic!() };
            answer = chip.answer(ask);
        }
        assert!(matches!(look.next(&made.job(), answer), Looked::Ask(_)));
        assert!(matches!(look.next(&made.job(), failed()), Looked::No(Why::Failed(_))));
        // It does not go on where it was.
        assert!(matches!(look.next(&made.job(), Answer::Holds(true)), Looked::No(_)));
    }
}

#[test]
fn a_write_that_did_not_arrive_ends_it() {
    let made = Made::new();
    let found = look(&made.job(), &mut Chip::new(&made.before)).unwrap();
    for (number, writes, state) in [(5, 1, State::Starts), (7, 2, State::MayNotStart)] {
        let mut chip = Chip::new(&made.before);
        let stopped =
            lead(&made.job(), &mut chip, &found, |n| (n == number).then_some(Answer::Holds(false))).unwrap_err();
        let range = made.steps.writes("yes").unwrap()[writes - 1].range();
        assert_eq!((stopped.why, stopped.state), (Why::NotWritten(range), state));
        assert_eq!(chip.writes(), writes);
    }
}

#[test]
fn another_reader_gets_nothing() {
    let made = Made::new();
    let mut other = Chip { address: "another one", ..Chip::new(&made.before) };
    assert_eq!(look(&made.job(), &mut other).err(), Some(Why::OtherReader));

    let found = look(&made.job(), &mut Chip::new(&made.before)).unwrap();
    let stopped = lead(&made.job(), &mut other, &found, |_| None).unwrap_err();
    assert_eq!(stopped, Stopped { at: None, why: Why::OtherReader, state: State::Untouched });
    assert_eq!(other.writes(), 0);
    let said = format!("{stopped:?} {}", stopped.why);
    assert!(!said.contains(OURS) && !said.contains("another one"), "no address is shown: {said}");
}

#[test]
fn a_reader_that_changed_while_the_question_was_open_gets_nothing() {
    let made = Made::new();
    let found = look(&made.job(), &mut Chip::new(&made.before)).unwrap();
    let mut strange = made.before.clone();
    strange[0x8000] ^= 1;
    strange[0] ^= 1;
    let mut further = made.before.clone();
    made.steps.writes("yes").unwrap()[0].apply(&mut further);
    for (flash, why) in [(strange, Why::Neither), (further, Why::Changed), (made.after(), Why::Changed)] {
        let mut chip = Chip::new(&flash);
        let stopped = lead(&made.job(), &mut chip, &found, |_| None).unwrap_err();
        assert_eq!(stopped, Stopped { at: None, why, state: State::Untouched });
        assert!(chip.writes() == 0 && !chip.asked.contains(&"ready".to_owned()));
    }
}

/// Both would begin with the same write. What is there now is still not what the owner said yes to.
#[test]
fn another_change_in_the_same_write_is_a_change_too() {
    let made = Made::new();
    let menu = made.steps.writes("yes").unwrap()[0].range();
    let cut = |left: u8| {
        let mut flash = made.before.clone();
        flash[menu.clone()].fill(left);
        flash
    };
    let found = look(&made.job(), &mut Chip::new(&cut(0xFF))).unwrap();
    let mut chip = Chip::new(&cut(0xA5));
    let stopped = lead(&made.job(), &mut chip, &found, |_| None).unwrap_err();
    assert_eq!((found.begin, stopped.why, stopped.state), (0, Why::Changed, State::Untouched));
    assert_eq!(chip.writes(), 0);
    lead(&made.job(), &mut Chip::new(&cut(0xFF)), &found, |_| None).unwrap();
}

/// Only what differs is read, in parts of 1 MB, and a list that is done has nothing left.
#[test]
fn it_goes_on_after_a_cut() {
    let made = Made::new();
    let menu = &made.steps.writes("yes").unwrap()[0];
    let mut cut = made.before.clone();
    cut[menu.range()].fill(0xFF);
    let mut chip = Chip::new(&cut);
    let found = look(&made.job(), &mut chip).unwrap();
    assert_eq!(found.begin, 0);
    assert!(found.flash[menu.range()] == cut[menu.range()] && found.flash[..0x9000] == cut[..0x9000]);
    assert_eq!(chip.asked.last().unwrap(), "read 0xf50000 0x7e000");
    lead(&made.job(), &mut chip, &found, |_| None).unwrap();
    assert!(chip.flash == made.after());
    assert_eq!(look(&made.job(), &mut chip).unwrap().begin, 2);
}

/// Then nothing starts from the first write on, whatever the part.
#[test]
fn a_loader_that_was_damaged_before_the_list_may_not_start() {
    let mut before = installed([true, true], 0).1;
    before[0x2000] ^= 0xFF;
    let made = Made::of(before);
    let found = look(&made.job(), &mut Chip::new(&made.before)).unwrap();
    let stopped = lead(&made.job(), &mut Chip::new(&made.before), &found, |n| (n == 4).then(failed)).unwrap_err();
    assert_eq!((stopped.at.unwrap().part, stopped.state), (Some(Part::Menu), State::MayNotStart));
}

/// An install needs a whole firmware before the write after which nothing else starts.
#[test]
fn what_has_to_be_whole_is_compared_before_the_write() {
    let (sold, now) = installed([true, true], 0);
    let backup = backup(&sold);
    let report = inkswitch_core::inside(&[profile()], "ESP32-S3", sold.clone());
    let names = ["One".to_owned(), "Two".to_owned()];
    let steps = inkswitch_core::install::plan(&profile(), &report, &backup, &built(), &names, "").unwrap().steps;
    let job = Job { address: OURS, work: Work::List(backup.before(), &steps) };
    let needed: Vec<usize> =
        steps.writes("yes").unwrap().iter().enumerate().filter(|(_, w)| w.needs.is_some()).map(|(i, _)| i).collect();
    assert!(!needed.is_empty());

    let mut whole = Chip::new(&sold);
    let found = look(&job, &mut whole).unwrap();
    whole.asked.clear();
    lead(&job, &mut whole, &found, |_| None).unwrap();
    assert!(whole.flash == now);
    assert_eq!(whole.writes(), steps.count());
    // Two comparisons in a row after "ready": the one after a write, and the one before the next.
    let ready = whole.asked.iter().position(|a| a == "ready").unwrap();
    let pairs: Vec<usize> = (ready + 1..whole.asked.len())
        .filter(|i| whole.asked[*i].starts_with("compare") && !whole.asked[i - 1].starts_with("write"))
        .collect();
    assert_eq!(pairs.len(), needed.len());
    for (number, i) in pairs.into_iter().zip(needed) {
        let mut chip = Chip::new(&sold);
        let stopped = lead(&job, &mut chip, &found, |n| (n == number).then_some(Answer::Holds(false))).unwrap_err();
        assert_eq!((stopped.why, stopped.at.unwrap().number), (Why::NotWhole, i + 1));
        assert_eq!(chip.writes(), i);
    }
}

/// A whole backup is not looked for on the reader: it goes over whatever is there. It is still that reader's own.
#[test]
fn a_whole_backup_is_one_write() {
    let made = Made::new();
    let job = Job { address: OURS, work: Work::Whole(&made.before) };
    let mut chip = Chip::new(&vec![0; made.before.len()]);
    let found = look(&job, &mut chip).unwrap();
    chip.asked.clear();
    lead(&job, &mut chip, &found, |_| None).unwrap();
    assert_eq!(chip.asked, ["address", "ready", "write 0x0 0x1000000", "compare 0x0 0x1000000 true"]);
    assert!(chip.flash == made.before);

    for (number, state) in
        [(0, State::Untouched), (1, State::Untouched), (2, State::MayNotStart), (3, State::MayNotStart)]
    {
        let stopped = lead(&job, &mut chip, &found, |n| (n == number).then(failed)).unwrap_err();
        assert_eq!(stopped.state, state);
        assert_eq!(stopped.at, (number > 1).then_some(Place { part: None, number: 1, of: 1 }));
    }
    let mut other = Chip { address: "another one", ..Chip::new(&chip.flash) };
    assert!(lead(&job, &mut other, &found, |_| None).is_err() && other.writes() == 0);
}

fn begin() -> Found {
    Found { begin: 0, flash: Vec::new() }
}

/// A backup, and a reader that differs from it in these places.
fn pieces(changed: &[usize]) -> (Vec<u8>, Chip) {
    let flash = Made::new().before;
    let mut chip = Chip::new(&flash);
    for at in changed {
        chip.flash[*at] ^= 1;
    }
    (flash, chip)
}

#[test]
fn a_piece_is_written_only_if_it_differs() {
    let (flash, mut chip) = pieces(&[0x8000, 3 * PIECE - 1, 0xFF_FFFF]);
    let job = Job { address: OURS, work: Work::Pieces(&flash) };
    lead(&job, &mut chip, &begin(), |_| None).unwrap();
    assert_eq!(chip.flash, flash);
    let writes: Vec<_> = chip.asked.iter().filter(|a| a.starts_with("write")).collect();
    assert_eq!(writes, ["write 0x0 0x10000", "write 0x20000 0x10000", "write 0xff0000 0x10000"]);
    assert_eq!(
        chip.asked[..5],
        ["address", "ready", "compare 0x0 0x10000 false", "write 0x0 0x10000", "compare 0x0 0x10000 true"]
    );
    assert_eq!(chip.asked.last().unwrap(), "compare 0x0 0x1000000 true");
}

/// Cut in the first piece, in a later one and in the last. The next run writes what is left, and what a firmware changed in between.
#[test]
fn a_cut_between_pieces_is_finished_by_the_next_run() {
    let changed = [0x1000, 0x9000, 5 * PIECE, 0xFF_0000];
    let (flash, _) = pieces(&[]);
    let job = Job { address: OURS, work: Work::Pieces(&flash) };
    for cut in 0..3 {
        let mut chip = pieces(&changed).1;
        let (mut lead_, mut answer, mut writes) = (Lead::new(&begin(), "yes").unwrap(), Answer::Begin, 0);
        let stopped = loop {
            match lead_.next(&job, answer) {
                Led::Ask(Ask::Write { offset, bytes }) if writes == cut => {
                    let at = offset as usize;
                    chip.flash[at..at + bytes.len()].fill(0xFF);
                    chip.flash[at..at + 0x4000].copy_from_slice(&bytes[..0x4000]);
                    answer = failed();
                }
                Led::Ask(ask) => {
                    writes += usize::from(matches!(ask, Ask::Write { .. }));
                    answer = chip.answer(ask);
                }
                Led::Stopped(stopped) => break stopped,
                Led::Done => panic!("it was cut"),
            }
        };
        assert_eq!(stopped.state, State::MayNotStart);
        chip.flash[0xE000] ^= 1;
        lead(&job, &mut chip, &begin(), |_| None).unwrap();
        assert_eq!(chip.flash, flash, "cut {cut}");
    }
}

#[test]
fn before_the_first_piece_is_written_nothing_happened() {
    let (flash, mut chip) = pieces(&[9 * PIECE]);
    let job = Job { address: OURS, work: Work::Pieces(&flash) };
    let stopped = lead(&job, &mut chip, &begin(), |i| (i == 6).then(failed)).unwrap_err();
    assert_eq!((stopped.state, chip.writes()), (State::Untouched, 0));

    // One that is as the backup has it gets no write at all.
    let (flash, mut chip) = pieces(&[]);
    let job = Job { address: OURS, work: Work::Pieces(&flash) };
    lead(&job, &mut chip, &begin(), |_| None).unwrap();
    assert_eq!(chip.writes(), 0);

    chip.address = "another one";
    let stopped = lead(&job, &mut chip, &begin(), |_| None).unwrap_err();
    assert_eq!((stopped.why, stopped.state, chip.writes()), (Why::OtherReader, State::Untouched, 0));
}

/// The one write of the command line and the pieces of the page leave the same flash.
#[test]
fn both_ways_to_restore_end_in_the_same_flash() {
    let (flash, _) = pieces(&[]);
    let erased = Chip::new(&vec![0xFF; flash.len()]).flash;
    let mut no_loader = flash.clone();
    no_loader[..0x9000].fill(0);
    for before in [erased, no_loader, pieces(&[0xE000, 0xFC_E000]).1.flash] {
        let ends = [Work::Whole(&flash), Work::Pieces(&flash)].map(|work| {
            let mut chip = Chip::new(&before);
            lead(&Job { address: OURS, work }, &mut chip, &begin(), |_| None).unwrap();
            chip.flash
        });
        assert!(ends[0] == ends[1] && ends[0] == flash);
    }
}
