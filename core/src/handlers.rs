use std::time::Duration;

use std::error::Error;

use crate::{progress::Progress, result::HitCount};

pub mod empty;
pub mod msgpack;

/// Why a [`ProgressHandler`] callback failed.
pub type HandlerError = Box<dyn Error + Send + Sync>;

/// What a [`ProgressHandler`] callback returns.
pub type HandlerResult<T = ()> = Result<T, HandlerError>;

/// Receives progress from a running research.
///
/// A failure from any callback stops the run and is returned as
/// [`WakuchinError::Handler`](crate::error::WakuchinError::Handler).
pub trait ProgressHandler: Send {
  /// Called once, before the first refresh, with the number of workers.
  ///
  /// # Errors
  ///
  /// Any error stops the run.
  #[inline]
  fn before_start(&mut self, _total_workers: usize) -> HandlerResult {
    Ok(())
  }

  /// Called on every refresh with the current state of every worker.
  ///
  /// # Errors
  ///
  /// Any error stops the run.
  fn handle(
    &mut self,
    progresses: &[Progress],
    hit_counts: &[HitCount],
    elapsed_time: Duration,
    current_diff: usize,
    all_done: bool,
  ) -> HandlerResult;

  /// Called once, after the last refresh of a completed run.
  ///
  /// # Errors
  ///
  /// Any error stops the run.
  #[inline]
  fn after_finish(&mut self) -> HandlerResult {
    Ok(())
  }

  /// Called instead of [`after_finish`](Self::after_finish) when the run is
  /// cancelled. Defaults to calling it.
  ///
  /// # Errors
  ///
  /// Any error stops the run.
  #[inline]
  fn on_accidental_stop(&mut self) -> HandlerResult {
    self.after_finish()
  }
}
