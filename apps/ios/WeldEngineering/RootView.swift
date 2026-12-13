import SwiftUI

/// Field application shell. Persistence and capture land in later phases.
struct RootView: View {
    var body: some View {
        TabView {
            DashboardView()
                .tabItem { Label("Dashboard", systemImage: "square.grid.2x2") }
            WeldIdentificationView()
                .tabItem { Label("Welds", systemImage: "qrcode.viewfinder") }
            EvidenceCaptureView()
                .tabItem { Label("Evidence", systemImage: "camera") }
            RecordsView()
                .tabItem { Label("Records", systemImage: "doc.text") }
        }
    }
}

#Preview {
    RootView()
}
