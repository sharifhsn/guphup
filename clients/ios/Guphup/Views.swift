import SwiftUI

private let accent = Color(red: 0.39, green: 0.24, blue: 0.95)

struct RootView: View {
    @Environment(AppModel.self) private var model
    @State private var showingCreate = false
    @State private var showingPrivateAccess = false
    @State private var showingSettings = false

    var body: some View {
        @Bindable var model = model
        NavigationStack {
            Group {
                if model.isLoading && model.calls.isEmpty {
                    ProgressView("Finding conversations…")
                } else if model.calls.isEmpty {
                    ContentUnavailableView(
                        "No calls yet",
                        systemImage: "waveform",
                        description: Text("Start one, open a private call, or retry when the API is running.")
                    )
                } else {
                    List(model.calls) { call in
                        NavigationLink(value: call) { CallRow(call: call) }
                    }
                    .listStyle(.plain)
                }
            }
            .navigationTitle("Guphup")
            .navigationDestination(for: Call.self) { CallDetailView(call: $0) }
            .toolbar {
                ToolbarItem(placement: .topBarLeading) {
                    Menu(model.profile.name) {
                        ForEach(DevProfile.profiles) { profile in
                            Button(profile.name) {
                                model.profile = profile
                                Task { await model.loadCalls() }
                            }
                        }
                    }
                }
                ToolbarItemGroup(placement: .topBarTrailing) {
                    Button { showingPrivateAccess = true } label: {
                        Image(systemName: "lock.open")
                    }
                    .accessibilityLabel("Open private call")
                    Button { showingCreate = true } label: {
                        Image(systemName: "plus.circle.fill")
                    }
                    .accessibilityLabel("Create call")
                    Button { showingSettings = true } label: {
                        Image(systemName: "gearshape")
                    }
                    .accessibilityLabel("Development settings")
                }
            }
            .refreshable { await model.loadCalls() }
        }
        .sheet(isPresented: $showingCreate) { CreateCallView() }
        .sheet(isPresented: $showingPrivateAccess) { PrivateAccessView() }
        .sheet(isPresented: $showingSettings) { DeveloperSettingsView() }
        .fullScreenCover(item: $model.activeCall) { call in
            NavigationStack { LiveRoomView(call: call) }
                .interactiveDismissDisabled()
        }
        .alert(
            "Couldn’t complete request",
            isPresented: Binding(
                get: { model.errorMessage != nil },
                set: { if !$0 { model.errorMessage = nil } }
            )
        ) {
            Button("Retry") { Task { await model.loadCalls() } }
            Button("Dismiss", role: .cancel) {}
        } message: {
            Text(model.errorMessage ?? "")
        }
        .task { await model.loadCalls() }
        .tint(accent)
    }
}

struct CallRow: View {
    let call: Call

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            HStack {
                Text(call.state.rawValue.uppercased())
                    .font(.caption.bold())
                    .foregroundStyle(accent)
                if call.visibility == .private { Image(systemName: "lock.fill").font(.caption) }
                Spacer()
                Label("\(call.participantCount)", systemImage: "person.2.fill")
                    .font(.caption)
                    .foregroundStyle(.secondary)
            }
            Text(call.title).font(.headline)
            Text("\(call.hostDisplayName) · quality \(call.ranking.total.formatted(.number.precision(.fractionLength(2))))")
                .font(.subheadline)
                .foregroundStyle(.secondary)
                .lineLimit(2)
        }
        .padding(.vertical, 8)
    }
}

struct CallDetailView: View {
    @Environment(AppModel.self) private var model
    @Environment(\.dismiss) private var dismiss
    let call: Call
    @State private var detail: Call?
    @State private var accessCode = ""
    @State private var joining = false
    @State private var followed = false
    @State private var rating = 5
    @State private var inviteRole: ParticipantRole = .listener
    @State private var invite: InviteResponse?
    @State private var showingReportConfirmation = false
    @State private var showingBlockConfirmation = false

    private var shown: Call { detail ?? call }
    private var isHost: Bool { shown.hostID == model.profile.id }

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 20) {
                Text(shown.title).font(.largeTitle.bold())
                Text(shown.description ?? "A live audio conversation.")
                    .foregroundStyle(.secondary)
                HStack {
                    Label(
                        shown.visibility.rawValue.capitalized,
                        systemImage: shown.visibility == .private ? "lock.fill" : "globe"
                    )
                    Spacer()
                    Text(shown.state.rawValue.capitalized)
                }
                .padding()
                .background(.thinMaterial, in: RoundedRectangle(cornerRadius: 16))

                quality

                if shown.state == .live {
                    if shown.visibility == .private && !isHost {
                        SecureField("Access code, if required", text: $accessCode)
                            .textFieldStyle(.roundedBorder)
                    }
                    Button { Task { await join() } } label: {
                        HStack {
                            if joining { ProgressView().tint(.white) }
                            Text(isHost ? "Enter as host" : "Join as listener")
                                .frame(maxWidth: .infinity)
                        }
                        .padding()
                    }
                    .buttonStyle(.borderedProminent)
                    .tint(accent)
                    .disabled(joining)
                } else if shown.state == .scheduled && isHost {
                    Button("Start now as host") { Task { await startAndJoin() } }
                        .buttonStyle(.borderedProminent)
                        .frame(maxWidth: .infinity)
                } else if shown.state == .scheduled {
                    Label("This call has not started", systemImage: "clock")
                        .foregroundStyle(.secondary)
                } else if shown.state == .ending && isHost {
                    Button("Retry ending media room") { Task { await retryEnd() } }
                        .buttonStyle(.borderedProminent)
                }

                if isHost { hostSharing } else { listenerActions }
            }
            .padding()
        }
        .task { await refresh() }
        .confirmationDialog("Report this call?", isPresented: $showingReportConfirmation) {
            Button("Report inappropriate content", role: .destructive) {
                Task { await report() }
            }
            Button("Cancel", role: .cancel) {}
        }
        .confirmationDialog("Block this host?", isPresented: $showingBlockConfirmation) {
            Button("Block host", role: .destructive) {
                Task { await blockHost() }
            }
            Button("Cancel", role: .cancel) {}
        } message: {
            Text("Their calls will disappear from discovery and neither of you can join the other’s calls.")
        }
    }

    private var quality: some View {
        let r = shown.ranking
        return VStack(alignment: .leading, spacing: 10) {
            Text("Why this call ranks here").font(.headline)
            HStack {
                Text(r.version)
                Spacer()
                Text(r.total.formatted(.number.precision(.fractionLength(2))))
                    .font(.headline)
            }
            ProgressView(value: r.total)
            metric("Bayesian rating", r.bayesianRating)
            metric("Retention", r.retention)
            metric("Repeat listeners", r.repeatListeners)
            metric("Follows", r.followsEarned)
            metric("Schedule reliability", r.scheduleReliability)
            if r.moderationPenalty + r.fraudPenalty > 0 {
                Text("Trust penalties: \((r.moderationPenalty + r.fraudPenalty).formatted(.percent.precision(.fractionLength(0))))")
                    .font(.caption)
                    .foregroundStyle(.orange)
            }
        }
        .padding()
        .background(Color.secondary.opacity(0.08), in: RoundedRectangle(cornerRadius: 16))
    }

    private var hostSharing: some View {
        VStack(alignment: .leading, spacing: 12) {
            Text("Invite someone").font(.headline)
            Text("Call ID: \(shown.id.uuidString)")
                .font(.caption.monospaced())
                .textSelection(.enabled)
            Picker("Role", selection: $inviteRole) {
                ForEach(ParticipantRole.allCases.filter { $0 != .host }) { role in
                    Text(role.rawValue.capitalized).tag(role)
                }
            }
            .pickerStyle(.segmented)
            Button("Create one-use invite") { Task { await createInvite() } }
            if let invite {
                Text(invite.inviteToken).font(.caption.monospaced()).textSelection(.enabled)
                ShareLink(
                    item: "Guphup call \(shown.id.uuidString)\nInvite: \(invite.inviteToken)",
                    subject: Text("Join my Guphup call")
                ) {
                    Label("Share invite", systemImage: "square.and.arrow.up")
                }
            } else {
                ShareLink(item: "Guphup call ID: \(shown.id.uuidString)") {
                    Label("Share call ID", systemImage: "square.and.arrow.up")
                }
            }
        }
        .padding()
        .background(Color.secondary.opacity(0.08), in: RoundedRectangle(cornerRadius: 16))
    }

    private var listenerActions: some View {
        VStack(alignment: .leading, spacing: 12) {
            Button { Task { await toggleFollow() } } label: {
                Label(followed ? "Following host" : "Follow host", systemImage: followed ? "checkmark.circle.fill" : "person.badge.plus")
            }
            HStack {
                Picker("Rating", selection: $rating) {
                    ForEach(1...5, id: \.self) { Text("\($0)").tag($0) }
                }
                .pickerStyle(.segmented)
                Button("Rate") { Task { await rate() } }
                    .buttonStyle(.borderedProminent)
            }
            Button("Report call", role: .destructive) { showingReportConfirmation = true }
            Button("Block host", role: .destructive) { showingBlockConfirmation = true }
        }
        .padding()
        .background(Color.secondary.opacity(0.08), in: RoundedRectangle(cornerRadius: 16))
    }

    private func metric(_ name: String, _ value: Double) -> some View {
        HStack {
            Text(name)
            Spacer()
            Text(value.formatted(.percent.precision(.fractionLength(0))))
                .foregroundStyle(.secondary)
        }
    }

    private func refresh() async {
        guard let api = model.api else { return }
        detail = try? await api.call(call.id)
    }

    private func join() async {
        joining = true
        defer { joining = false }
        do {
            try await model.join(shown, accessCode: accessCode.isEmpty ? nil : accessCode)
        } catch {
            model.errorMessage = error.localizedDescription
        }
    }

    private func startAndJoin() async {
        guard let api = model.api else { return }
        do {
            try await api.start(shown.id)
            let started = try await api.call(shown.id)
            detail = started
            try await model.join(started)
        } catch {
            model.errorMessage = error.localizedDescription
        }
    }

    private func createInvite() async {
        do { invite = try await model.api?.createInvite(shown.id, role: inviteRole) }
        catch { model.errorMessage = error.localizedDescription }
    }

    private func retryEnd() async {
        do {
            try await model.api?.end(shown.id)
            await model.loadCalls()
        } catch { model.errorMessage = error.localizedDescription }
    }

    private func toggleFollow() async {
        guard let api = model.api else { return }
        do {
            try await api.follow(hostID: shown.hostID, followed: !followed)
            followed.toggle()
        } catch { model.errorMessage = error.localizedDescription }
    }

    private func rate() async {
        do { try await model.api?.rate(shown.id, rating: rating) }
        catch { model.errorMessage = error.localizedDescription }
    }

    private func report() async {
        do { try await model.api?.report(shown.id, reason: "inappropriate_content", details: nil) }
        catch { model.errorMessage = error.localizedDescription }
    }

    private func blockHost() async {
        do {
            try await model.api?.block(userID: shown.hostID, blocked: true)
            await model.loadCalls()
            dismiss()
        } catch { model.errorMessage = error.localizedDescription }
    }
}

struct CreateCallView: View {
    @Environment(AppModel.self) private var model
    @Environment(\.dismiss) private var dismiss
    @State private var title = ""
    @State private var description = ""
    @State private var isPrivate = false
    @State private var code = ""
    @State private var schedule = false
    @State private var date = Date().addingTimeInterval(3600)
    @State private var creating = false

    var body: some View {
        NavigationStack {
            Form {
                Section("Conversation") {
                    TextField("Title", text: $title)
                    TextField("Description", text: $description, axis: .vertical)
                }
                Section("Access") {
                    Toggle("Private call", isOn: $isPrivate)
                    if isPrivate {
                        SecureField("Access code (6+ characters)", text: $code)
                    }
                }
                Section("Timing") {
                    Toggle("Schedule for later", isOn: $schedule)
                    if schedule { DatePicker("Starts", selection: $date) }
                }
            }
            .navigationTitle("Start a call")
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
                ToolbarItem(placement: .confirmationAction) {
                    Button(creating ? "Creating…" : "Create") { Task { await create() } }
                        .disabled(creating || title.trimmingCharacters(in: .whitespaces).isEmpty || (isPrivate && code.count < 6))
                }
            }
        }
    }

    private func create() async {
        guard let api = model.api else { return }
        creating = true
        defer { creating = false }
        do {
            let call = try await api.create(
                CreateCallRequest(
                    title: title,
                    description: description.isEmpty ? nil : description,
                    visibility: isPrivate ? .private : .public,
                    accessCode: isPrivate ? code : nil,
                    scheduledAt: schedule ? date : nil
                )
            )
            dismiss()
            if schedule {
                await model.loadCalls()
            } else {
                try await model.join(call)
            }
        } catch { model.errorMessage = error.localizedDescription }
    }
}

struct PrivateAccessView: View {
    @Environment(AppModel.self) private var model
    @Environment(\.dismiss) private var dismiss
    @State private var callID = ""
    @State private var accessCode = ""
    @State private var inviteToken = ""
    @State private var joining = false

    var body: some View {
        NavigationStack {
            Form {
                Section {
                    TextField("Call ID", text: $callID)
                        .textInputAutocapitalization(.never)
                        .autocorrectionDisabled()
                    SecureField("Access code", text: $accessCode)
                    TextField("Or one-use invite token", text: $inviteToken)
                        .textInputAutocapitalization(.never)
                        .autocorrectionDisabled()
                } header: {
                    Text("Call")
                } footer: {
                    Text("Ask the host to share the call ID and either its access code or a one-use invite.")
                }
            }
            .navigationTitle("Open private call")
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
                ToolbarItem(placement: .confirmationAction) {
                    Button(joining ? "Joining…" : "Join") { Task { await join() } }
                        .disabled(joining || UUID(uuidString: callID) == nil)
                }
            }
        }
    }

    private func join() async {
        guard let id = UUID(uuidString: callID), let api = model.api else { return }
        joining = true
        defer { joining = false }
        do {
            let grant = try await api.join(
                id,
                accessCode: accessCode.isEmpty ? nil : accessCode,
                inviteToken: inviteToken.isEmpty ? nil : inviteToken
            )
            let call = try await api.call(id)
            try await model.connect(call, grant: grant)
            dismiss()
        } catch { model.errorMessage = error.localizedDescription }
    }
}

struct DeveloperSettingsView: View {
    @Environment(AppModel.self) private var model
    @Environment(\.dismiss) private var dismiss

    var body: some View {
        @Bindable var model = model
        NavigationStack {
            Form {
                Section("Local sign-in") {
                    Picker("Identity", selection: $model.profile) {
                        ForEach(DevProfile.profiles) { Text($0.name).tag($0) }
                    }
                }
                Section {
                    TextField("API URL", text: $model.baseURLText)
                        .textInputAutocapitalization(.never)
                        .keyboardType(.URL)
                        .autocorrectionDisabled()
                } header: {
                    Text("Backend")
                } footer: {
                    Text("The simulator uses 127.0.0.1. A physical iPhone needs this Mac’s LAN URL or the deployed HTTPS API.")
                }
            }
            .navigationTitle("Development")
            .toolbar {
                ToolbarItem(placement: .confirmationAction) {
                    Button("Apply") {
                        dismiss()
                        Task { await model.loadCalls() }
                    }
                }
            }
        }
    }
}

struct LiveRoomView: View {
    @Environment(AppModel.self) private var model
    let call: Call
    @State private var ending = false

    var body: some View {
        VStack(spacing: 28) {
            Spacer()
            Image(systemName: model.room.state == .reconnecting ? "wifi.exclamationmark" : "waveform.circle.fill")
                .font(.system(size: 88))
                .foregroundStyle(accent)
            VStack(spacing: 8) {
                Text(call.title)
                    .font(.title.bold())
                    .multilineTextAlignment(.center)
                    .lineLimit(2)
                    .minimumScaleFactor(0.75)
                Text(model.room.state.rawValue.capitalized).foregroundStyle(.secondary)
                Label("\(model.room.participantCount) connected", systemImage: "person.2")
                if let notice = model.room.audioNotice {
                    Text(notice).font(.caption).foregroundStyle(.orange)
                }
            }
            Spacer()

            if model.room.state == .disconnected {
                Text("The host ended the call or the media connection closed.")
                    .multilineTextAlignment(.center)
                    .foregroundStyle(.secondary)
                Button("Done") { Task { await finishAfterDisconnect() } }
                    .buttonStyle(.borderedProminent)
            } else {
                if model.room.role.canPublishMicrophone {
                    Button {
                        Task { await model.room.setMicrophone(enabled: !model.room.microphoneEnabled) }
                    } label: {
                        Label(
                            model.room.microphoneEnabled ? "Mute" : "Turn on microphone",
                            systemImage: model.room.microphoneEnabled ? "mic.slash.fill" : "mic.fill"
                        )
                        .frame(maxWidth: .infinity)
                        .padding()
                    }
                    .buttonStyle(.borderedProminent)
                    .tint(model.room.microphoneEnabled ? .red : accent)
                } else {
                    Label("Listening", systemImage: "headphones").padding()
                }
                HStack {
                    Button("Leave", role: .destructive) { Task { await leave() } }
                    if model.room.role == .host {
                        Spacer()
                        Button("End call", role: .destructive) { Task { await end() } }
                            .disabled(ending)
                    }
                }
                .padding(.horizontal)
            }
        }
        .padding()
        .navigationBarBackButtonHidden()
        .alert(
            "Audio error",
            isPresented: Binding(
                get: { model.room.errorMessage != nil },
                set: { if !$0 { model.room.errorMessage = nil } }
            )
        ) {
            Button("Dismiss", role: .cancel) {}
        } message: {
            Text(model.room.errorMessage ?? "")
        }
    }

    private func leave() async {
        _ = try? await model.api?.leave(call.id)
        await model.room.disconnect()
        finish()
    }

    private func end() async {
        ending = true
        defer { ending = false }
        do {
            try await model.api?.end(call.id)
            await model.room.disconnect()
            finish()
        } catch { model.errorMessage = error.localizedDescription }
    }

    private func finish() {
        model.activeCall = nil
        Task { await model.loadCalls() }
    }

    private func finishAfterDisconnect() async {
        _ = try? await model.api?.leave(call.id)
        await model.room.disconnect()
        finish()
    }
}
