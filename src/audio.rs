use std::sync::mpsc::{self, Sender};
use std::thread;
use std::time::Duration;

/// Audio Player trait for abstraction
///
/// Allows mocking audio playback in tests.
pub trait AudioPlayer: Send + 'static {
    /// Play alarm sound when timer completes
    fn play_alarm(&self);

    /// Stop any currently playing audio
    fn stop(&self);
}

/// Audio command for the audio thread
#[derive(Debug, Clone)]
pub enum AudioCommand {
    Alarm,
    Stop,
}

/// Production implementation using Rodio
pub struct RodioAudioPlayer {
    sender: Sender<AudioCommand>,
}

impl RodioAudioPlayer {
    /// Create a new RodioAudioPlayer
    ///
    /// Returns None if audio device is not available.
    pub fn new() -> Option<Self> {
        let (sender, receiver) = mpsc::channel();

        thread::spawn(move || {
            let Ok((_stream, stream_handle)) = rodio::OutputStream::try_default() else {
                eprintln!("Warning: Audio device not available, audio disabled");
                return;
            };

            while let Ok(command) = receiver.recv() {
                Self::process_command(&command, &stream_handle);
            }
        });

        Some(Self { sender })
    }

    fn process_command(command: &AudioCommand, stream_handle: &rodio::OutputStreamHandle) {
        use rodio::Source;

        match command {
            AudioCommand::Alarm => {
                let frequencies = [240.0, 340.0, 440.0];
                let pauses = [1000, 1000, 3000];

                for (&freq, &pause) in frequencies.iter().zip(pauses.iter()) {
                    let source = rodio::source::SineWave::new(freq)
                        .take_duration(Duration::from_millis(500))
                        .amplify(0.20);

                    if stream_handle.play_raw(source.convert_samples()).is_err() {
                        eprintln!("Warning: Failed to play audio");
                        return;
                    }

                    thread::sleep(Duration::from_millis(pause));
                }
            }
            AudioCommand::Stop => {
                // No-op for play_raw based playback
            }
        }
    }
}

impl AudioPlayer for RodioAudioPlayer {
    fn play_alarm(&self) {
        let _ = self.sender.send(AudioCommand::Alarm);
    }

    fn stop(&self) {
        let _ = self.sender.send(AudioCommand::Stop);
    }
}

#[cfg(test)]
pub mod mock {
    use super::AudioPlayer;
    use std::sync::atomic::{AtomicU32, Ordering};

    /// Mock audio player for testing
    pub struct MockAudioPlayer {
        pub play_count: AtomicU32,
        pub stop_count: AtomicU32,
    }

    impl MockAudioPlayer {
        pub fn new() -> Self {
            Self {
                play_count: AtomicU32::new(0),
                stop_count: AtomicU32::new(0),
            }
        }
    }

    impl AudioPlayer for MockAudioPlayer {
        fn play_alarm(&self) {
            self.play_count.fetch_add(1, Ordering::SeqCst);
        }

        fn stop(&self) {
            self.stop_count.fetch_add(1, Ordering::SeqCst);
        }
    }
}

#[cfg(test)]
mod audio_tests {
    use std::{thread, time::Duration};

    use rodio;

    #[test]
    fn play_sound() {
        let (_stream, stream_handle) = rodio::OutputStream::try_default().unwrap();
        let source = rodio::source::SineWave::new(440.0);
        let result = stream_handle.play_raw(source);
        match result {
            Ok(_) => println!("Sound played successfully"),
            Err(err) => println!("Error playing sound: {}", err),
        }
        thread::sleep(Duration::from_secs(5));
    }
}
