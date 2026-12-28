//! Bounded first-screen orchestration with no hardware dependencies.
//! The caller supplies real, checked operations. This is not a board proof.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action { VerifyOff, PaintChunk, Service, EnableBacklight }

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Reply { Ack, Drawing(u16), Complete, Failed }

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error<E> { InvalidGeometry, Port(E), WrongReply, FrameFailed, WrongProgress }

fn ack<E>(reply: Reply) -> Result<(), Error<E>> {
    if reply == Reply::Ack { Ok(()) } else { Err(Error::WrongReply) }
}

/// Exactly one bounded first frame. Rejects premature completion, overlong
/// or repeated progress, or any transport/guard failure without enabling
/// the backlight. Does not initialize hardware or retry a failed operation.
pub fn present<E>(
    rows: u16,
    chunk: u16,
    mut run: impl FnMut(Action) -> Result<Reply, E>,
) -> Result<(), Error<E>> {
    if rows == 0 || chunk == 0 { return Err(Error::InvalidGeometry); }
    let mut done = 0u16;
    while done < rows {
        let expected = done.saturating_add(chunk).min(rows);
        ack(run(Action::VerifyOff).map_err(Error::Port)?)?;
        match run(Action::PaintChunk).map_err(Error::Port)? {
            Reply::Drawing(n) if n == expected && expected < rows => {
                done = n;
                ack(run(Action::Service).map_err(Error::Port)?)?;
            }
            Reply::Complete if expected == rows => {
                ack(run(Action::VerifyOff).map_err(Error::Port)?)?;
                ack(run(Action::EnableBacklight).map_err(Error::Port)?)?;
                return Ok(());
            }
            Reply::Failed => return Err(Error::FrameFailed),
            Reply::Drawing(_) | Reply::Complete => return Err(Error::WrongProgress),
            Reply::Ack => return Err(Error::WrongReply),
        }
    }
    // Completion always returns from the final guarded branch above.
    Err(Error::WrongProgress)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::vec::Vec;

    fn normal(action: Action, rows: &mut u16) -> Reply {
        if action == Action::PaintChunk {
            *rows += 8;
            if *rows == 320 { Reply::Complete } else { Reply::Drawing(*rows) }
        } else { Reply::Ack }
    }

    #[test]
    fn exact_first_frame_order_and_delayed_backlight() {
        let mut trace = Vec::new();
        let mut rows = 0;
        assert_eq!(present(320,8,|action| { trace.push(action); Ok::<_,u8>(normal(action,&mut rows)) }), Ok(()));
        assert_eq!(rows,320);
        let mut expected = Vec::new();
        for i in 1..=40 {
            expected.extend([Action::VerifyOff,Action::PaintChunk]);
            if i<40 { expected.push(Action::Service); }
        }
        expected.extend([Action::VerifyOff,Action::EnableBacklight]);
        assert_eq!(trace,expected);
    }

    #[test]
    fn every_failure_prefix_stops_without_retry_or_later_unblank() {
        for failure in 0..121 {
            let mut rows=0;
            let mut trace=Vec::new();
            assert_eq!(present(320,8,|action| {
                trace.push(action);
                if trace.len()-1==failure { return Err(9u8); }
                Ok(normal(action,&mut rows))
            }),Err(Error::Port(9)));
            assert_eq!(trace.len(),failure+1);
            // At the last operation the unblank attempt itself may fail; no
            // earlier operation failure may even attempt unblank.
            if failure<120 { assert!(!trace.contains(&Action::EnableBacklight)); }
        }
    }

    #[test]
    fn malformed_progress_and_early_completion_never_unblank() {
        for reply in [Reply::Drawing(0),Reply::Drawing(9),Reply::Complete,Reply::Failed,Reply::Ack] {
            let mut trace=Vec::new();
            assert!(present(320,8,|action| {
                trace.push(action);
                Ok::<_,u8>(if action==Action::PaintChunk { reply } else { Reply::Ack })
            }).is_err());
            assert_eq!(trace,[Action::VerifyOff,Action::PaintChunk]);
        }
    }

    #[test]
    fn partial_final_chunk_and_invalid_config() {
        let mut rows=0;
        let mut trace=Vec::new();
        assert_eq!(present(10,8,|action| {
            trace.push(action);
            if action==Action::PaintChunk {
                rows+=1;
                return Ok::<_,u8>(if rows==2 { Reply::Complete } else { Reply::Drawing(8) });
            }
            Ok(Reply::Ack)
        }),Ok(()));
        assert_eq!(rows,2);
        for (height,chunk) in [(0,8),(320,0)] {
            assert_eq!(present::<u8>(height,chunk,|_| panic!("invalid geometry must be inert")),
                Err(Error::InvalidGeometry));
        }
    }
}
