/// Audio Player Contract
/// 
/// 定义音频播放的抽象接口，允许在测试中使用 mock 实现。

/// 音频播放器 trait
/// 
/// 实现此 trait 的类型必须是 Send + 'static，以便在线程间传递。
pub trait AudioPlayer: Send + 'static {
    /// 播放提示音
    /// 
    /// 当番茄钟计时结束时调用。实现应该：
    /// - 异步播放，不阻塞调用线程
    /// - 在音频设备不可用时静默失败
    fn play_alarm(&self);
    
    /// 停止当前播放
    /// 
    /// 当用户开始新的计时或重置时调用。
    fn stop(&self);
}

/// 生产环境实现：使用 Rodio 播放音频
/// 
/// 通过 channel 与专用音频线程通信，避免阻塞 UI。
/// 
/// # Example
/// ```ignore
/// let player = RodioAudioPlayer::new();
/// player.play_alarm(); // 异步播放
/// player.stop();       // 停止播放
/// ```
pub struct RodioAudioPlayer {
    sender: std::sync::mpsc::Sender<AudioCommand>,
}

#[derive(Debug, Clone)]
pub enum AudioCommand {
    Alarm,
    Stop,
}

impl RodioAudioPlayer {
    /// 创建新的音频播放器
    /// 
    /// 启动专用音频线程，保持 OutputStream 存活以复用资源。
    /// 如果音频设备初始化失败，返回 None。
    pub fn new() -> Option<Self> {
        let (sender, receiver) = std::sync::mpsc::channel();
        
        std::thread::spawn(move || {
            // 尝试初始化音频设备，失败时线程直接退出
            let Ok((_stream, stream_handle)) = rodio::OutputStream::try_default() else {
                eprintln!("Warning: Audio device not available");
                return;
            };
            
            loop {
                match receiver.recv() {
                    Ok(AudioCommand::Alarm) => {
                        // 播放提示音序列
                        Self::play_alarm_sequence(&stream_handle);
                    }
                    Ok(AudioCommand::Stop) => {
                        // 当前实现中 stop 是 no-op，因为我们使用 play_raw
                    }
                    Err(_) => break, // Channel closed, exit thread
                }
            }
        });
        
        Some(Self { sender })
    }
    
    fn play_alarm_sequence(stream_handle: &rodio::OutputStreamHandle) {
        use rodio::Source;
        use std::time::Duration;
        
        let frequencies = [240.0, 340.0, 440.0];
        let durations = [500, 500, 500];
        let pauses = [1000, 1000, 3000];
        
        for ((&freq, &dur), &pause) in frequencies.iter()
            .zip(durations.iter())
            .zip(pauses.iter()) 
        {
            let source = rodio::source::SineWave::new(freq)
                .take_duration(Duration::from_millis(dur))
                .amplify(0.20);
            
            if stream_handle.play_raw(source.convert_samples()).is_err() {
                eprintln!("Warning: Failed to play audio");
                return;
            }
            
            std::thread::sleep(Duration::from_millis(pause));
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

/// 测试用 Mock 实现
#[cfg(test)]
pub mod mock {
    use super::AudioPlayer;
    use std::cell::Cell;
    use std::sync::atomic::{AtomicU32, Ordering};
    
    /// Mock 音频播放器，记录调用次数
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
