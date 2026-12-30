import SwiftUI

struct ContentView: View {
    @EnvironmentObject var cm: ConnectionManager
    @State private var showScanner = false
    @State private var scannedPayload = ""

    var body: some View {
        TabView {
            // Connect tab
            VStack(spacing: 20) {
                Text("Audio Stream")
                    .font(.largeTitle)
                Text(cm.status)
                    .foregroundColor(cm.isConnected ? .green : .secondary)
                if cm.isConnected {
                    Button("Disconnect") { cm.disconnect() }
                        .buttonStyle(.borderedProminent)
                } else {
                    Button("Scan QR Code") { showScanner = true }
                        .buttonStyle(.borderedProminent)
                }
                LabeledContent("Host", value: cm.host.isEmpty ? "-" : cm.host)
                LabeledContent("Chunks", value: "\(cm.chunkCount)")
            }
            .padding()
            .tabItem { Label("Connect", systemImage: "wifi") }

            // Player tab
            VStack(spacing: 20) {
                Image(systemName: cm.isConnected ? "speaker.wave.3.fill" : "speaker.slash")
                    .font(.system(size: 60))
                Text(cm.isConnected ? "Receiving audio..." : "Not connected")
                ProgressView(value: Double(cm.audioLevel))
            }
            .padding()
            .tabItem { Label("Player", systemImage: "play.circle") }

            // Visualizer tab
            VisualizerView()
                .tabItem { Label("Visualizer", systemImage: "waveform") }

            // Settings tab
            SettingsView()
                .tabItem { Label("Settings", systemImage: "gear") }
        }
        .sheet(isPresented: $showScanner) {
            QRScannerView { payload in
                showScanner = false
                cm.connectFromQR(payload)
            }
        }
    }
}
