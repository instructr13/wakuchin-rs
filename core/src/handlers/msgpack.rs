use std::io::Write;
use std::time::Duration;

use base64::engine::general_purpose;
use base64::Engine as _;
use serde::Serialize;

use crate::progress::{DoneDetail, ProcessingDetail, Progress, ProgressKind};
use crate::result::HitCount;

use super::{HandlerResult, ProgressHandler};

#[derive(Clone, Debug, Serialize)]
struct MsgpackProgress<'a> {
  progresses: &'a [Progress],
  hit_counts: &'a [HitCount],
  current_rate: f64,
  remaining_time: f64,
  tries: usize,
  all_done: bool,
}

/// Serializes one progress report into `buf`.
fn encode(
  tries: usize,
  progresses: &[Progress],
  hit_counts: &[HitCount],
  elapsed_time: Duration,
  current_diff: usize,
  all_done: bool,
  buf: &mut Vec<u8>,
) -> HandlerResult {
  let current_total: usize = progresses
    .iter()
    .map(|progress| match progress {
      Progress(ProgressKind::Processing(ProcessingDetail {
        current, ..
      })) => *current,
      Progress(ProgressKind::Done(DoneDetail { total, .. })) => *total,
      _ => 0,
    })
    .sum::<usize>()
    .min(tries);

  let elapsed_time = elapsed_time.as_secs_f64();

  // Both stay finite: a report with no elapsed time or no progress yet has no
  // rate, and `NaN`/`inf` would reach whatever reads the stream.
  #[allow(clippy::cast_precision_loss)] // an estimate, not an exact count
  let current_rate = if elapsed_time > 0.0 {
    current_diff as f64 / elapsed_time
  } else {
    0.0
  };
  #[allow(clippy::cast_precision_loss)] // an estimate, not an exact count
  let remaining_time = if current_rate > 0.0 {
    (tries - current_total) as f64 / current_rate
  } else {
    0.0
  };

  let progress = MsgpackProgress {
    progresses,
    hit_counts,
    current_rate,
    remaining_time,
    tries,
    all_done,
  };

  progress.serialize(&mut rmp_serde::Serializer::new(buf))?;

  Ok(())
}

/// Writes each progress report to `writer` as base64-encoded msgpack.
pub struct MsgpackBase64ProgressHandler<W> {
  tries: usize,
  writer: W,
  buf: Vec<u8>,
}

impl<W: Write + Send> MsgpackBase64ProgressHandler<W> {
  /// `tries` is the total the run was asked for, used to estimate the time
  /// remaining.
  pub fn new(tries: usize, writer: W) -> Self {
    Self {
      tries,
      writer,
      buf: Vec::new(),
    }
  }

  /// Gives back the writer.
  pub fn into_inner(self) -> W {
    self.writer
  }
}

impl<W: Write + Send> ProgressHandler for MsgpackBase64ProgressHandler<W> {
  fn handle(
    &mut self,
    progresses: &[Progress],
    hit_counts: &[HitCount],
    elapsed_time: Duration,
    current_diff: usize,
    all_done: bool,
  ) -> HandlerResult {
    self.buf.clear();

    encode(
      self.tries,
      progresses,
      hit_counts,
      elapsed_time,
      current_diff,
      all_done,
      &mut self.buf,
    )?;

    let encoded = general_purpose::STANDARD.encode(&self.buf);

    self.writer.write_all(encoded.as_bytes())?;

    Ok(())
  }
}

/// Writes each progress report to `writer` as raw msgpack.
pub struct MsgpackProgressHandler<W> {
  tries: usize,
  writer: W,
  buf: Vec<u8>,
}

impl<W: Write + Send> MsgpackProgressHandler<W> {
  /// `tries` is the total the run was asked for, used to estimate the time
  /// remaining.
  pub fn new(tries: usize, writer: W) -> Self {
    Self {
      tries,
      writer,
      buf: Vec::new(),
    }
  }

  /// Gives back the writer.
  pub fn into_inner(self) -> W {
    self.writer
  }
}

impl<W: Write + Send> ProgressHandler for MsgpackProgressHandler<W> {
  fn handle(
    &mut self,
    progresses: &[Progress],
    hit_counts: &[HitCount],
    elapsed_time: Duration,
    current_diff: usize,
    all_done: bool,
  ) -> HandlerResult {
    self.buf.clear();

    encode(
      self.tries,
      progresses,
      hit_counts,
      elapsed_time,
      current_diff,
      all_done,
      &mut self.buf,
    )?;

    self.writer.write_all(&self.buf)?;

    Ok(())
  }
}

#[cfg(test)]
mod test {
  use std::time::Duration;

  use crate::handlers::HandlerResult;

  use base64::engine::general_purpose;
  use base64::Engine;

  use serde::Deserialize;

  use crate::handlers::ProgressHandler;
  use crate::progress::{ProcessingDetail, Progress, ProgressKind};
  use crate::result::HitCount;

  use super::MsgpackBase64ProgressHandler;
  use super::MsgpackProgressHandler;

  /// The wire format is an array in field order, so every field is named.
  #[derive(Deserialize)]
  struct Report(
    serde::de::IgnoredAny,
    serde::de::IgnoredAny,
    f64,
    f64,
    serde::de::IgnoredAny,
    serde::de::IgnoredAny,
  );

  #[test]
  fn test_msgpack_base64_progress() -> HandlerResult {
    let tries = 100;
    let mut handler = MsgpackBase64ProgressHandler::new(tries, Vec::new());

    let progresses =
      vec![Progress(ProgressKind::Processing(ProcessingDetail {
        current: 0,
        total: 100,
        id: 0,
        wakuchin: "WKNCWKNC".into(),
      }))];

    let hit_counts = vec![HitCount {
      chars: "あ".into(),
      hits: 0,
    }];

    let elapsed_time = Duration::from_secs(1);
    let current_diff = 1;
    let all_done = false;

    handler.handle(
      &progresses,
      &hit_counts,
      elapsed_time,
      current_diff,
      all_done,
    )?;

    let result_vec = handler.into_inner();

    let result = String::from_utf8(result_vec)?;

    assert_eq!(
      "lpGBqlByb2Nlc3NpbmeUAKhXS05DV0tOQwBkkZKj44GCAMs/8AAAAAAAAMtAWQAAAAAAAGTC",
      result
    );

    Ok(())
  }

  #[test]
  fn test_msgpack_progress() -> HandlerResult {
    let tries = 100;
    let mut handler = MsgpackProgressHandler::new(tries, Vec::new());

    let progresses =
      vec![Progress(ProgressKind::Processing(ProcessingDetail {
        current: 0,
        total: 100,
        id: 0,
        wakuchin: "WKNCWKNC".into(),
      }))];

    let hit_counts = vec![HitCount {
      chars: "あ".into(),
      hits: 0,
    }];

    let elapsed_time = Duration::from_secs(1);
    let current_diff = 1;
    let all_done = false;

    handler.handle(
      &progresses,
      &hit_counts,
      elapsed_time,
      current_diff,
      all_done,
    )?;

    let result_vec = handler.into_inner();

    let result = general_purpose::STANDARD.encode(result_vec);

    assert_eq!(
      "lpGBqlByb2Nlc3NpbmeUAKhXS05DV0tOQwBkkZKj44GCAMs/8AAAAAAAAMtAWQAAAAAAAGTC",
      result
    );

    Ok(())
  }

  #[test]
  fn no_elapsed_time_does_not_produce_a_non_finite_rate() -> HandlerResult {
    let mut handler = MsgpackProgressHandler::new(100, Vec::new());

    handler.handle(&[], &[], Duration::ZERO, 0, false)?;

    let report: Report = rmp_serde::from_slice(&handler.into_inner())?;

    assert!(report.2.is_finite(), "current_rate");
    assert!(report.3.is_finite(), "remaining_time");

    Ok(())
  }
}
