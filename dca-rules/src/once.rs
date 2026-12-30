//! A workspace read once per process, and each rule run once over it.
//!
//! Every rule is a test of its own, and the test harness gives each test its own thread. The syntax
//! trees cannot cross threads, so one thread per workspace reads it, keeps it and answers what the
//! tests ask; the tests get plain values back.

use std::any::Any;
use std::cell::RefCell;
use std::collections::HashMap;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::path::Path;
use std::sync::Mutex;
use std::sync::mpsc::{Sender, channel};

use crate::{Outcome, Workspace};

/// A workspace and what the rules run over it so far answered.
pub(crate) struct Read {
    pub(crate) ws: Workspace,
    outcomes: RefCell<HashMap<String, Outcome>>,
}

impl Read {
    /// What the rule `id` answers over this workspace; it runs the first time it is asked for.
    pub(crate) fn run(&self, id: &str) -> Outcome {
        if let Some(known) = self.outcomes.borrow().get(id) {
            return known.clone();
        }
        let outcome = crate::run(&self.ws, id);
        self.outcomes
            .borrow_mut()
            .insert(id.to_string(), outcome.clone());
        outcome
    }
}

type Question = Box<dyn FnOnce(&Result<Read, String>) + Send>;

static READERS: Mutex<Option<HashMap<String, Sender<Question>>>> = Mutex::new(None);

/// Asks the workspace around `dir`, reading it the first time this process asks for it. A panic
/// while answering is the asking test's own; `Err` says why the workspace cannot be read.
pub(crate) fn ask<A: Send + 'static>(
    dir: &str,
    question: impl FnOnce(&Read) -> A + Send + 'static,
) -> Result<A, String> {
    let (answer, answered) = channel::<Result<Result<A, String>, Box<dyn Any + Send>>>();
    let asked: Question = Box::new(move |read| {
        let said = catch_unwind(AssertUnwindSafe(|| {
            read.as_ref().map(question).map_err(String::clone)
        }));
        // The asking test waits for the answer until it has it.
        let _ = answer.send(said);
    });
    reader(dir)
        .send(asked)
        .unwrap_or_else(|_| panic!("the reader of {dir} is gone"));
    match answered.recv() {
        Ok(Ok(said)) => said,
        Ok(Err(panicked)) => resume_unwind(panicked),
        Err(_) => panic!("the reader of {dir} is gone"),
    }
}

/// The thread that holds the workspace around `dir`, started where there is none yet.
fn reader(dir: &str) -> Sender<Question> {
    let mut readers = READERS.lock().unwrap_or_else(|broken| broken.into_inner());
    readers
        .get_or_insert_with(HashMap::new)
        .entry(dir.to_string())
        .or_insert_with(|| {
            let (questions, asked) = channel::<Question>();
            let dir = dir.to_string();
            std::thread::spawn(move || {
                let read = catch_unwind(|| Workspace::load(Path::new(&dir)))
                    .unwrap_or_else(|_| Err("reading it panicked".to_string()))
                    .map(|ws| Read {
                        ws,
                        outcomes: RefCell::default(),
                    });
                for question in asked {
                    question(&read);
                }
            });
            questions
        })
        .clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn conforming() -> String {
        concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/conforming").to_string()
    }

    /// Where the workspace a question finds lies in memory: the same one for every thread.
    fn place(dir: &str) -> usize {
        ask(dir, |read| std::ptr::from_ref(&read.ws) as usize).expect("the fixture is read")
    }

    #[test]
    fn every_thread_asks_the_same_workspace() {
        let first = place(&conforming());
        let others: Vec<_> = (0..4)
            .map(|_| std::thread::spawn(|| place(&conforming())))
            .collect();
        for other in others {
            assert_eq!(other.join().expect("it answers"), first);
        }
    }

    #[test]
    fn a_panic_is_the_asking_tests_own_and_the_next_question_is_answered() {
        let panicked = std::panic::catch_unwind(|| ask(&conforming(), |_| panic!("no such rule")));
        assert!(panicked.is_err());
        assert_ne!(place(&conforming()), 0);
    }

    #[test]
    fn a_directory_without_a_workspace_says_why() {
        let said = ask("/", |_| ()).expect_err("there is no workspace");
        assert!(said.contains("no Cargo.toml"), "{said}");
    }

    #[test]
    fn a_rule_answers_the_same_the_second_time() {
        let twice = ask(&conforming(), |read| {
            let first = format!("{:?}", read.run("DCA-TAC-001"));
            (first, format!("{:?}", read.run("DCA-TAC-001")))
        });
        let (first, second) = twice.expect("the fixture is read");
        assert_eq!(first, second);
    }
}
