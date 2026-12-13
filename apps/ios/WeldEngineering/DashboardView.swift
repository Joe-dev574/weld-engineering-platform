import SwiftUI

struct DashboardView: View {
    var body: some View {
        NavigationStack {
            List {
                Section("Projects") {
                    Text("No active projects")
                        .foregroundStyle(.secondary)
                }
                Section("Field status") {
                    LabeledContent("Unsynchronized records", value: "0")
                    LabeledContent("Awaiting verification", value: "0")
                }
                Section("Platform") {
                    Text("Phase 0 foundation. Local capture and sync are not enabled yet.")
                        .font(.footnote)
                        .foregroundStyle(.secondary)
                }
            }
            .navigationTitle("Dashboard")
        }
    }
}
