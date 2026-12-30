import SwiftUI

struct VisualizerView: View {
    @EnvironmentObject var cm: ConnectionManager
    @State private var bars: [CGFloat] = Array(repeating: 0.1, count: 32)

    var body: some View {
        VStack {
            Text("Audio Visualizer")
                .font(.headline)
            GeometryReader { geo in
                HStack(spacing: 2) {
                    ForEach(0..<bars.count, id: \.self) { i in
                        RoundedRectangle(cornerRadius: 2)
                            .fill(Color.accentColor)
                            .frame(width: (geo.size.width - CGFloat(bars.count) * 2) / CGFloat(bars.count),
                                   height: max(4, bars[i] * geo.size.height))
                    }
                }
                .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .bottom)
            }
            .frame(height: 200)
        }
        .onReceive(Timer.publish(every: 0.05, on: .main, in: .common).autoconnect()) { _ in
            let level = cm.audioLevel
            for i in bars.indices {
                bars[i] = CGFloat(level) * (0.5 + 0.5 * sin(Double(i) * 0.4 + Double.random(in: 0...1)))
                bars[i] = min(1.0, max(0.05, bars[i]))
            }
        }
    }
}
