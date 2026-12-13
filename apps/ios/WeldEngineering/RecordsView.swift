import SwiftUI

struct RecordsView: View {
    var body: some View {
        NavigationStack {
            List {
                Text("WPS / PQR")
                Text("Materials")
                Text("Production")
                Text("Inspection")
            }
            .navigationTitle("Records")
        }
    }
}
