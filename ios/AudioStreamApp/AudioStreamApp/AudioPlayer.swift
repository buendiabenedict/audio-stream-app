import AVFoundation
import Foundation

class AudioPlayer {
    private let engine = AVAudioEngine()
    private let playerNode = AVAudioPlayerNode()
    private let format: AVAudioFormat
    private var isStarted = false
    var currentLevel: Float = 0

    init() {
        format = AVAudioFormat(commonFormat: .pcmFormatInt16,
                               sampleRate: 48000,
                               channels: 2,
                               interleaved: true)!
        engine.attach(playerNode)
        engine.connect(playerNode, to: engine.mainMixerNode, format: format)
        do {
            try engine.start()
            isStarted = true
            playerNode.play()
        } catch {
            print("Audio engine start error: \(error)")
        }
    }

    func enqueue(_ data: Data) {
        let frameCount = data.count / 4 // 2 channels * 2 bytes
        guard frameCount > 0 else { return }
        guard let buffer = AVAudioPCMBuffer(pcmFormat: format, frameCapacity: AVAudioFrameCount(frameCount)) else { return }
        buffer.frameLength = AVAudioFrameCount(frameCount)
        data.withUnsafeBytes { raw in
            if let base = raw.baseAddress {
                memcpy(buffer.int16ChannelData![0], base, data.count)
            }
        }
        // Compute RMS level
        var sum: Float = 0
        data.withUnsafeBytes { raw in
            let samples = raw.bindMemory(to: Int16.self)
            for i in 0..<samples.count {
                let v = Float(samples[i]) / 32768.0
                sum += v * v
            }
        }
        currentLevel = sqrt(sum / Float(max(data.count / 2, 1)))
        playerNode.scheduleBuffer(buffer, completionHandler: nil)
    }

    func setVolume(_ v: Float) {
        playerNode.volume = v
    }

    func stop() {
        playerNode.stop()
        engine.stop()
    }
}
