use std::io;
use std::num::NonZeroUsize;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::available_parallelism;

use rune::Waker;
use rune::task;

use crate::processing::{self, ProcessingError, Settings};
use crate::settings::ProcessingSettings;
use crate::state::ProcessedOutput;

pub struct JobResult {
    pub path: PathBuf,
    pub generation: u64,
    pub result: Result<ProcessedOutput, ProcessingError>,
}

pub struct Jobs {
    pub limit: usize,
    pub running: usize,
    sender: Sender<JobResult>,
    receiver: Receiver<JobResult>,
    waker: Option<Waker>,
}

impl Default for Jobs {
    fn default() -> Self {
        Self::with_limit(available_parallelism().map_or(1, NonZeroUsize::get))
    }
}

impl Jobs {
    pub fn with_limit(limit: usize) -> Self {
        let (sender, receiver) = mpsc::channel();
        Self {
            limit: limit.max(1),
            running: 0,
            sender,
            receiver,
            waker: None,
        }
    }

    pub fn set_waker(&mut self, waker: Waker) {
        self.waker = Some(waker);
    }

    pub fn spawn(
        &self,
        path: PathBuf,
        settings: ProcessingSettings,
        generation: u64,
    ) -> io::Result<()> {
        let sender = self.sender.clone();
        let waker = self.waker.clone();
        task::spawn_background("optimage-process", move || {
            let settings = Settings::from(settings.optimization_level);
            let result = processing::optimize(&path, &settings);
            let _ = sender.send(JobResult {
                path,
                generation,
                result,
            });
            if let Some(waker) = waker {
                waker();
            }
        })
    }

    pub fn try_recv(&self) -> Option<JobResult> {
        self.receiver.try_recv().ok()
    }
}
