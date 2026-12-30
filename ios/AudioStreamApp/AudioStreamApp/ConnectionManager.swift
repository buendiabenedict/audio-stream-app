import Foundation
import Network
import Combine

class ConnectionManager: ObservableObject {
    @Published var isConnected = false
    @Published var status = "Disconnected"
    @Published var host = ""
    @Published var port: UInt16 = 7878
    @Published var token = ""
    @Published var chunkCount: UInt64 = 0
    @Published var audioLevel: Float = 0

    private var connection: NWConnection?
    private var audioPlayer: AudioPlayer?
    private let queue = DispatchQueue(label: "audio.network")

    init() {
        audioPlayer = AudioPlayer()
    }

    func connect(host: String, port: UInt16, token: String) {
        self.host = host
        self.port = port
        self.token = token
        status = "Connecting..."

        let nwPort = NWEndpoint.Port(rawValue: port)!
        let conn = NWConnection(host: NWEndpoint.Host(host), port: nwPort, using: .tcp)
        self.connection = conn

        conn.stateUpdateHandler = { [weak self] state in
            DispatchQueue.main.async {
                switch state {
                case .ready:
                    self?.isConnected = true
                    self?.status = "Connected"
                    self?.authenticate()
                case .failed(let err):
                    self?.isConnected = false
                    self?.status = "Failed: \(err.localizedDescription)"
                case .cancelled:
                    self?.isConnected = false
                    self?.status = "Disconnected"
                default:
                    break
                }
            }
        }
        conn.start(queue: queue)
    }

    private func authenticate() {
        guard let conn = connection else { return }
        // Send token (padded to 36 bytes)
        var tokenBytes = token.data(using: .utf8) ?? Data()
        while tokenBytes.count < 36 { tokenBytes.append(0) }
        conn.send(content: tokenBytes, completion: .contentProcessed { [weak self] error in
            if let error = error {
                DispatchQueue.main.async { self?.status = "Auth send error: \(error)" }
                return
            }
            // Read auth response
            conn.receive(minimumIncompleteLength: 8, maximumLength: 8) { [weak self] data, _, _, _ in
                let resp = String(data: data ?? Data(), encoding: .utf8) ?? ""
                if resp == "AUTH_OK" {
                    DispatchQueue.main.async { self?.status = "Streaming" }
                    self?.receiveLoop()
                } else {
                    DispatchQueue.main.async { self?.status = "Auth failed" }
                    self?.disconnect()
                }
            }
        })
    }

    private func receiveLoop() {
        guard let conn = connection else { return }
        // Read 4-byte length prefix
        conn.receive(minimumIncompleteLength: 4, maximumLength: 4) { [weak self] data, _, isComplete, error in
            if let error = error {
                DispatchQueue.main.async { self?.status = "Receive error: \(error)" }
                self?.disconnect()
                return
            }
            if isComplete { self?.disconnect(); return }
            guard let data = data, data.count == 4 else { self?.receiveLoop(); return }
            let len = data.withUnsafeBytes { $0.load(as: UInt32.self) }.littleEndian
            // Read payload
            conn.receive(minimumIncompleteLength: Int(len), maximumLength: Int(len)) { [weak self] payload, _, _, _ in
                if let payload = payload {
                    self?.audioPlayer?.enqueue(payload)
                    DispatchQueue.main.async {
                        self?.chunkCount += 1
                        self?.audioLevel = self?.audioPlayer?.currentLevel ?? 0
                    }
                }
                self?.receiveLoop()
            }
        }
    }

    func disconnect() {
        connection?.cancel()
        connection = nil
        DispatchQueue.main.async {
            self.isConnected = false
            self.status = "Disconnected"
        }
    }

    func parseQR(_ payload: String) -> (host: String, port: UInt16, token: String)? {
        guard let data = payload.data(using: .utf8),
              let json = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
              let ip = json["ip"] as? String,
              let port = json["port"] as? Int,
              let token = json["token"] as? String else { return nil }
        return (ip, UInt16(port), token)
    }

    func connectFromQR(_ payload: String) {
        if let info = parseQR(payload) {
            connect(host: info.host, port: info.port, token: info.token)
        }
    }
}
