use std::error::Error;
use std::fmt::{self, Display, Formatter};
use std::io;

use thiserror::Error;

use crate::handlers::HandlerError;

/// A pattern that could not be compiled.
///
/// Carries the part of the underlying error a user can act on as its message,
/// and the underlying error itself as its [`source`](Error::source).
#[derive(Debug)]
pub struct PatternError {
  message: String,
  source: Box<dyn Error + Send + Sync>,
}

impl PatternError {
  pub(crate) fn new(
    message: String,
    source: impl Error + Send + Sync + 'static,
  ) -> Self {
    Self {
      message,
      source: Box::new(source),
    }
  }

  /// What is wrong with the pattern, without the surrounding context.
  #[must_use]
  pub fn message(&self) -> &str {
    &self.message
  }
}

impl Display for PatternError {
  fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
    f.write_str(&self.message)
  }
}

impl Error for PatternError {
  fn source(&self) -> Option<&(dyn Error + 'static)> {
    Some(&*self.source)
  }
}

/// Error type for wakuchin.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum WakuchinError {
  /// The run was interrupted before it finished.
  #[error("cancelled")]
  Cancelled,
  /// You may specify bad number of times.
  #[error("times cannot be zero")]
  TimesIsZero,
  /// `times` is past [`MAX_TIMES`](crate::MAX_TIMES).
  #[error(
    "times cannot exceed {max}, but {times} was given: beyond that the number \
     of distinct wakuchin arrangements no longer fits in a 64-bit integer, so \
     the size of the space being searched cannot be represented"
  )]
  TimesTooLarge { times: usize, max: usize },
  /// The candidate space is too large for an exact answer.
  #[error(
    "the candidate space for times = {times} is too large to enumerate, so \
     there is no exact answer to give"
  )]
  SpaceTooLarge { times: usize },
  /// A result output format name that is not recognised.
  #[error("'{0}': unknown result output format")]
  UnknownResultOutputFormat(String),
  /// Writing out a result failed.
  #[error("error while serializing result: {0}")]
  SerializeError(#[source] io::Error),
  /// The interrupt handler could not be installed.
  #[error("could not install the interrupt handler: {0}")]
  SignalHandler(#[source] io::Error),
  /// The number of logical CPUs could not be determined.
  #[error("could not determine the number of available CPUs: {0}")]
  Parallelism(#[source] io::Error),
  /// A pattern failed to compile.
  #[error(transparent)]
  Pattern(#[from] PatternError),
  /// A progress handler reported a failure.
  #[error("progress handler failed: {0}")]
  Handler(#[from] HandlerError),
}
