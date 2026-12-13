import SwiftUI

struct WeldIdentificationView: View {
    var body: some View {
        NavigationStack {
            ContentUnavailableView(
                "Identify a weld",
                systemImage: "qrcode.viewfinder",
                description: Text("QR scanning and weld search will be added in later phases.")
            )
            .navigationTitle("Welds")
        }
    }
}
