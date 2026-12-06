//! Plays the bundled recordings on a thread of its own, so that Stop really stops them.

use rodio::{Decoder, OutputStream, OutputStreamBuilder, Sink};
use std::io::Cursor;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

const ADHAN: &[u8] = include_bytes!("../../assets/audio/adhan.mp3");
/// The Fajr recording, with "as-salatu khayrun min an-nawm": Fajr only (copy of apps/shared/audio).
const FAJR: &[u8] = include_bytes!("../../assets/audio/adhan-fajr.mp3");
const CHIME: &[u8] = include_bytes!("../../assets/audio/chime.wav");
/// Length of the adhan recording.
pub const ADHAN_SECONDS: u32 = 203;
/// Length of the Fajr recording.
pub const FAJR_SECONDS: u32 = 243;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Clip {
    Adhan,
    Fajr,
    Chime,
}

impl Clip {
    fn bytes(self) -> &'static [u8] {
        match self {
            Clip::Adhan => ADHAN,
            Clip::Fajr => FAJR,
            Clip::Chime => CHIME,
        }
    }

    /// The call for a prayer: Fajr has its own recording, every other prayer the standard one.
    pub fn for_prayer(prayer: ms_core::model::Prayer) -> Clip {
        if prayer == ms_core::model::Prayer::Fajr { Clip::Fajr } else { Clip::Adhan }
    }

    /// How long the recording runs.
    pub fn seconds(self) -> u32 {
        match self {
            Clip::Adhan => ADHAN_SECONDS,
            Clip::Fajr => FAJR_SECONDS,
            Clip::Chime => 3,
        }
    }
}

enum Command {
    Play { clip: Clip, volume: f32, id: u64 },
    Volume(f32),
    Stop,
}

pub struct Player {
    commands: Sender<Command>,
    last_id: AtomicU64,
}

struct Playing {
    // Dropping the stream silences it.
    _stream: OutputStream,
    sink: Sink,
    id: u64,
    give_up: Instant,
}

fn open(clip: Clip, volume: f32, id: u64) -> Result<Playing, String> {
    let (bytes, seconds) = (clip.bytes(), clip.seconds());
    let mut stream = OutputStreamBuilder::open_default_stream().map_err(|e| e.to_string())?;
    stream.log_on_drop(false);
    let sink = Sink::connect_new(stream.mixer());
    sink.set_volume(volume);
    sink.append(Decoder::new(Cursor::new(bytes)).map_err(|e| e.to_string())?);
    Ok(Playing { _stream: stream, sink, id, give_up: Instant::now() + Duration::from_secs(u64::from(seconds) + 15) })
}

/// 0 to 100 from the settings, on a curve that sounds even.
fn gain(volume: u32) -> f32 {
    if cfg!(debug_assertions) && std::env::var_os("MS_MUTE").is_some() {
        return 0.0;
    }
    (volume.min(100) as f32 / 100.0).powf(1.7)
}

impl Player {
    /// `ended` hears the id of a clip that finished by itself, or why it could not play.
    pub fn new(ended: impl Fn(u64, Result<(), String>) + Send + 'static) -> Player {
        let (commands, inbox) = mpsc::channel();
        std::thread::spawn(move || {
            let mut playing: Option<Playing> = None;
            loop {
                match inbox.recv_timeout(Duration::from_millis(200)) {
                    Ok(Command::Play { clip, volume, id }) => {
                        drop(playing.take());
                        match open(clip, volume, id) {
                            Ok(p) => playing = Some(p),
                            Err(e) => ended(id, Err(e)),
                        }
                    }
                    Ok(Command::Volume(v)) => {
                        if let Some(p) = &playing {
                            p.sink.set_volume(v);
                        }
                    }
                    Ok(Command::Stop) => playing = None,
                    Err(RecvTimeoutError::Timeout) => {}
                    Err(RecvTimeoutError::Disconnected) => break,
                }
                // A sound device taken away mid-clip never finishes: do not wait for it for ever.
                if playing.as_ref().is_some_and(|p| p.sink.empty() || Instant::now() > p.give_up) {
                    if let Some(p) = playing.take() {
                        ended(p.id, Ok(()));
                    }
                }
            }
        });
        Player { commands, last_id: AtomicU64::new(0) }
    }

    pub fn play(&self, clip: Clip, volume: u32) -> u64 {
        let id = self.last_id.fetch_add(1, Ordering::SeqCst) + 1;
        let _ = self.commands.send(Command::Play { clip, volume: gain(volume), id });
        id
    }

    pub fn volume(&self, volume: u32) {
        let _ = self.commands.send(Command::Volume(gain(volume)));
    }

    pub fn stop(&self) {
        let _ = self.commands.send(Command::Stop);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ms_core::model::Prayer;

    #[test]
    fn fajr_alone_has_its_own_recording() {
        assert_eq!(Clip::for_prayer(Prayer::Fajr), Clip::Fajr);
        for p in [Prayer::Dhuhr, Prayer::Asr, Prayer::Maghrib, Prayer::Isha] {
            assert_eq!(Clip::for_prayer(p), Clip::Adhan, "{p:?}");
        }
        assert_ne!(Clip::Fajr.bytes(), Clip::Adhan.bytes());
    }

    #[test]
    fn recordings_decode_and_match_their_stated_length() {
        for clip in [Clip::Adhan, Clip::Fajr] {
            let decoder = Decoder::new(Cursor::new(clip.bytes())).expect("decodes");
            let seconds = rodio::Source::total_duration(&decoder).map(|d| d.as_secs_f32());
            if let Some(s) = seconds {
                assert!((s - clip.seconds() as f32).abs() < 3.0, "{clip:?} is {s} s, stated {}", clip.seconds());
            }
        }
    }
}
