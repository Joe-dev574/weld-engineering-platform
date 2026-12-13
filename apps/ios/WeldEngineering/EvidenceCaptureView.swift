import SwiftUI

struct EvidenceCaptureView: View {
    var body: some View {
        NavigationStack {
            ContentUnavailableView(
                "Evidence capture",
                systemImage: "camera",
                description: Text("Photographs, document scans, and voice notes land in Phase 5.")
            )
            .navigationTitle("Evidence")
        }
    }
}
