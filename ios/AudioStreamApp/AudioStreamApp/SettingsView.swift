import SwiftUI

struct SettingsView: View {
    @EnvironmentObject var cm: ConnectionManager
    @State private var manualHost = ""
    @State private var manualPort = "7878"
    @State private var manualToken = ""

    var body: some View {
        Form {
            Section("Manual Connection") {
                TextField("Host IP", text: $manualHost)
                TextField("Port", text: $manualPort)
                TextField("Token", text: $manualToken)
                Button("Connect") {
                    if let p = UInt16(manualPort) {
                        cm.connect(host: manualHost, port: p, token: manualToken)
                    }
                }
            }
            Section("Info") {
                LabeledContent("Status", value: cm.status)
                LabeledContent("Chunks received", value: "\(cm.chunkCount)")
                LabeledContent("Format", value: "PCM 48kHz 16-bit stereo")
            }
        }
    }
}
