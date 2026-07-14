package com.guphub.app.ui

import android.Manifest
import android.content.pm.PackageManager
import androidx.activity.compose.BackHandler
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilterChip
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Slider
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import androidx.core.content.ContextCompat
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.guphub.app.AppDestination
import com.guphub.app.AppUiState
import com.guphub.app.BuildConfig
import com.guphub.app.GuphubViewModel
import com.guphub.app.audio.AudioRoomManager
import com.guphub.app.audio.AudioRoomState
import com.guphub.app.data.Call
import com.guphub.app.data.CallState
import com.guphub.app.data.CallVisibility
import com.guphub.app.data.DevProfile
import com.guphub.app.data.ParticipantRole
import java.time.Instant
import java.time.LocalDate
import java.time.OffsetDateTime
import java.time.ZoneId
import java.time.format.DateTimeFormatter
import java.time.format.FormatStyle
import kotlin.math.roundToInt

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun GuphubApp(model: GuphubViewModel, audioRoom: AudioRoomManager) {
    val ui by model.ui.collectAsStateWithLifecycle()
    val audio by audioRoom.state.collectAsStateWithLifecycle()
    val context = LocalContext.current
    val microphonePermission = rememberLauncherForActivityResult(
        ActivityResultContracts.RequestPermission(),
    ) { granted ->
        if (granted) model.setMicrophoneEnabled(true) else model.microphonePermissionDenied()
    }
    val canNavigateBack = ui.destination != AppDestination.Home &&
        ui.destination != AppDestination.LiveRoom
    BackHandler(enabled = canNavigateBack) { model.goHome() }

    Scaffold(
        modifier = Modifier.fillMaxSize(),
        containerColor = MaterialTheme.colorScheme.background,
        topBar = {
            if (ui.destination != AppDestination.LiveRoom) {
                TopAppBar(
                    title = {
                        Text(
                            when (ui.destination) {
                                AppDestination.Home -> "Guphub"
                                AppDestination.Detail -> "Call details"
                                AppDestination.Create -> "Start a call"
                                AppDestination.PrivateAccess -> "Open private call"
                                AppDestination.Settings -> "Development settings"
                                AppDestination.LiveRoom -> "Live"
                            },
                        )
                    },
                    navigationIcon = {
                        if (canNavigateBack) {
                            TextButton(onClick = model::goHome) { Text("Back") }
                        }
                    },
                )
            }
        },
    ) { padding ->
        Box(
            modifier = Modifier
                .fillMaxSize()
                .padding(padding),
        ) {
            when (ui.destination) {
                AppDestination.Home -> HomeScreen(ui, model)
                AppDestination.Detail -> ui.selectedCall?.let { call ->
                    CallDetailScreen(ui, call, model)
                }
                AppDestination.Create -> CreateCallScreen(model)
                AppDestination.PrivateAccess -> PrivateAccessScreen(model)
                AppDestination.Settings -> SettingsScreen(ui, model)
                AppDestination.LiveRoom -> LiveRoomScreen(
                    ui = ui,
                    audio = audio,
                    onMicrophoneToggle = { enabled ->
                        if (enabled && ContextCompat.checkSelfPermission(
                                context,
                                Manifest.permission.RECORD_AUDIO,
                            ) != PackageManager.PERMISSION_GRANTED
                        ) {
                            microphonePermission.launch(Manifest.permission.RECORD_AUDIO)
                        } else {
                            model.setMicrophoneEnabled(enabled)
                        }
                    },
                    onLeave = model::leaveActiveCall,
                    onEnd = model::endActiveCall,
                )
            }

            if (ui.loading) {
                LinearProgressIndicator(
                    modifier = Modifier
                        .fillMaxWidth()
                        .align(Alignment.TopCenter),
                )
            }
        }
    }

    ui.error?.let { message ->
        AlertDialog(
            onDismissRequest = model::clearError,
            title = { Text("Couldn’t complete request") },
            text = { Text(message) },
            confirmButton = {
                TextButton(onClick = model::clearError) { Text("Dismiss") }
            },
        )
    }
}

@Composable
private fun HomeScreen(ui: AppUiState, model: GuphubViewModel) {
    var selectedDay by remember { mutableStateOf(LocalDate.now()) }
    val visibleCalls = ui.calls.filter { call ->
        call.state == CallState.LIVE || call.scheduledLocalDate() == selectedDay
    }
    Column(
        modifier = Modifier
            .fillMaxSize()
            .padding(horizontal = 20.dp),
    ) {
        Spacer(Modifier.height(10.dp))
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            Button(
                onClick = { selectedDay = LocalDate.now() },
                modifier = Modifier.weight(1f).height(52.dp),
            ) {
                Text("View", style = MaterialTheme.typography.titleMedium)
            }
            OutlinedButton(
                onClick = model::showCreate,
                modifier = Modifier.weight(1f).height(52.dp),
            ) {
                Text("Host", style = MaterialTheme.typography.titleMedium)
            }
        }
        Spacer(Modifier.height(24.dp))
        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text("Schedule", style = MaterialTheme.typography.headlineSmall, fontWeight = FontWeight.Bold)
            Spacer(Modifier.weight(1f))
            ProfilePicker(ui.profile, model::selectProfile)
        }
        Spacer(Modifier.height(12.dp))
        WeekCalendar(selectedDay = selectedDay, onSelect = { selectedDay = it })
        Spacer(Modifier.height(18.dp))
        Row(modifier = Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
            Text(
                selectedDay.format(DateTimeFormatter.ofLocalizedDate(FormatStyle.FULL)),
                style = MaterialTheme.typography.titleMedium,
                modifier = Modifier.weight(1f),
            )
            TextButton(onClick = model::showPrivateAccess) { Text("Have a code?") }
        }
        Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.End) {
            TextButton(onClick = model::refreshCalls) { Text("Refresh") }
            TextButton(onClick = model::showSettings) { Text("Settings") }
        }
        if (ui.calls.isEmpty() && !ui.loading) {
            EmptyState()
        } else if (visibleCalls.isEmpty() && !ui.loading) {
            Column(
                modifier = Modifier.fillMaxWidth().padding(vertical = 44.dp),
                horizontalAlignment = Alignment.CenterHorizontally,
            ) {
                Text("Nothing scheduled", style = MaterialTheme.typography.titleMedium)
                Text(
                    "Choose another day or host a conversation.",
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
        } else {
            LazyColumn(
                verticalArrangement = Arrangement.spacedBy(10.dp),
                modifier = Modifier.fillMaxSize(),
            ) {
                items(visibleCalls, key = { it.id }) { call ->
                    CallCard(call = call, onClick = { model.showCall(call) })
                }
                item { Spacer(Modifier.height(24.dp)) }
            }
        }
    }
}

@Composable
private fun WeekCalendar(selectedDay: LocalDate, onSelect: (LocalDate) -> Unit) {
    val today = LocalDate.now()
    Row(
        modifier = Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()),
        horizontalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        repeat(7) { offset ->
            val day = today.plusDays(offset.toLong())
            val selected = day == selectedDay
            Column(
                modifier = Modifier
                    .width(48.dp)
                    .background(
                        if (selected) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.surface,
                        RoundedCornerShape(10.dp),
                    )
                    .border(
                        1.dp,
                        if (selected) MaterialTheme.colorScheme.primary else Color.Black.copy(alpha = 0.08f),
                        RoundedCornerShape(10.dp),
                    )
                    .clickable { onSelect(day) }
                    .padding(vertical = 10.dp),
                horizontalAlignment = Alignment.CenterHorizontally,
            ) {
                Text(
                    day.format(DateTimeFormatter.ofPattern("EEEEE")),
                    style = MaterialTheme.typography.labelSmall,
                    color = if (selected) MaterialTheme.colorScheme.onPrimary else MaterialTheme.colorScheme.onSurface,
                )
                Text(
                    day.dayOfMonth.toString(),
                    fontWeight = FontWeight.SemiBold,
                    color = if (selected) MaterialTheme.colorScheme.onPrimary else MaterialTheme.colorScheme.onSurface,
                )
            }
        }
    }
}

@Composable
private fun ProfilePicker(selected: DevProfile, onSelect: (DevProfile) -> Unit) {
    var expanded by remember { mutableStateOf(false) }
    Box {
        OutlinedButton(onClick = { expanded = true }) {
            Text("Using ${selected.name}")
        }
        DropdownMenu(expanded = expanded, onDismissRequest = { expanded = false }) {
            DevProfile.profiles.forEach { profile ->
                DropdownMenuItem(
                    text = { Text(profile.name) },
                    onClick = {
                        expanded = false
                        onSelect(profile)
                    },
                )
            }
        }
    }
}

@Composable
private fun CallCard(call: Call, onClick: () -> Unit) {
    Card(
        modifier = Modifier
            .fillMaxWidth()
            .clickable(onClick = onClick),
        shape = RoundedCornerShape(14.dp),
        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
        elevation = CardDefaults.cardElevation(defaultElevation = 0.dp),
    ) {
        Column(Modifier.padding(18.dp)) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Text(
                    call.state.name,
                    style = MaterialTheme.typography.labelMedium,
                    color = MaterialTheme.colorScheme.primary,
                )
                if (call.visibility == CallVisibility.PRIVATE) {
                    Text("  •  PRIVATE", style = MaterialTheme.typography.labelMedium)
                }
                Spacer(Modifier.weight(1f))
                Text("${call.participantCount} listening")
            }
            Text(
                call.title,
                style = MaterialTheme.typography.titleMedium,
                fontWeight = FontWeight.SemiBold,
                modifier = Modifier.padding(top = 8.dp),
            )
            Text(
                call.scheduledTimeLabel(),
                style = MaterialTheme.typography.bodyMedium,
                fontWeight = FontWeight.Medium,
                modifier = Modifier.padding(top = 4.dp),
            )
            Text(
                "${hostName(call.hostId)} · ${(call.ranking.total * 100).roundToInt()}% quality",
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
    }
}

private fun parseScheduledInstant(value: String): Instant? =
    runCatching { Instant.parse(value) }.getOrElse {
        runCatching { OffsetDateTime.parse(value).toInstant() }.getOrNull()
    }

private fun Call.scheduledLocalDate(): LocalDate? = scheduledAt
    ?.let(::parseScheduledInstant)
    ?.atZone(ZoneId.systemDefault())
    ?.toLocalDate()

private fun Call.scheduledTimeLabel(): String = if (state == CallState.LIVE) {
    "On air now"
} else scheduledAt?.let {
    parseScheduledInstant(it)
        ?.atZone(ZoneId.systemDefault())
        ?.format(DateTimeFormatter.ofPattern("h:mm a"))
} ?: "Unscheduled"

@Composable
private fun CallDetailScreen(ui: AppUiState, call: Call, model: GuphubViewModel) {
    val isHost = call.hostId == ui.profile.id
    var accessCode by remember(call.id) { mutableStateOf("") }
    var rating by remember(call.id) { mutableIntStateOf(5) }
    var inviteRole by remember(call.id) { mutableStateOf(ParticipantRole.LISTENER) }
    var confirmReport by remember { mutableStateOf(false) }
    var confirmBlock by remember { mutableStateOf(false) }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .padding(20.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        Text(call.title, style = MaterialTheme.typography.headlineLarge, fontWeight = FontWeight.Bold)
        Text(
            call.description ?: "A live audio conversation.",
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )
        StatusCard(call)
        QualityCard(call)

        when (call.state) {
            CallState.LIVE -> {
                if (call.visibility == CallVisibility.PRIVATE && !isHost) {
                    OutlinedTextField(
                        value = accessCode,
                        onValueChange = { accessCode = it },
                        label = { Text("Access code, if required") },
                        modifier = Modifier.fillMaxWidth(),
                    )
                }
                Button(
                    onClick = { model.joinSelected(accessCode.ifBlank { null }) },
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Text(if (isHost) "Enter as host" else "Join as listener")
                }
            }
            CallState.SCHEDULED -> if (isHost) {
                Button(onClick = model::startAndJoin, modifier = Modifier.fillMaxWidth()) {
                    Text("Start now as host")
                }
            } else {
                Text("This call has not started yet.")
            }
            CallState.ENDING -> if (isHost) {
                Button(onClick = model::endActiveCall, modifier = Modifier.fillMaxWidth()) {
                    Text("Retry ending media room")
                }
            }
            CallState.ENDED -> Text("This conversation has ended.")
        }

        if (isHost) {
            HostActions(
                call = call,
                inviteRole = inviteRole,
                onRoleChange = { inviteRole = it },
                inviteToken = ui.invite?.inviteToken,
                onCreateInvite = { model.createInvite(inviteRole) },
            )
        } else {
            ListenerActions(
                followed = ui.followed,
                rating = rating,
                onRatingChange = { rating = it },
                onFollow = model::toggleFollow,
                onRate = { model.rate(rating) },
                onReport = { confirmReport = true },
                onBlock = { confirmBlock = true },
            )
        }
        Spacer(Modifier.height(24.dp))
    }

    if (confirmReport) {
        AlertDialog(
            onDismissRequest = { confirmReport = false },
            title = { Text("Report this call?") },
            text = { Text("This sends an inappropriate-content report to the local trust queue.") },
            confirmButton = {
                TextButton(onClick = {
                    confirmReport = false
                    model.report()
                }) { Text("Report") }
            },
            dismissButton = {
                TextButton(onClick = { confirmReport = false }) { Text("Cancel") }
            },
        )
    }
    if (confirmBlock) {
        AlertDialog(
            onDismissRequest = { confirmBlock = false },
            title = { Text("Block this host?") },
            text = {
                Text("Their calls disappear from discovery and neither of you can join the other’s calls.")
            },
            confirmButton = {
                TextButton(onClick = {
                    confirmBlock = false
                    model.blockHost()
                }) { Text("Block") }
            },
            dismissButton = {
                TextButton(onClick = { confirmBlock = false }) { Text("Cancel") }
            },
        )
    }
}

@Composable
private fun StatusCard(call: Call) {
    Card(colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceVariant)) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(16.dp),
        ) {
            Text(if (call.visibility == CallVisibility.PRIVATE) "Private" else "Public")
            Spacer(Modifier.weight(1f))
            Text(call.state.name.lowercase().replaceFirstChar(Char::uppercase))
        }
    }
}

@Composable
private fun QualityCard(call: Call) {
    val score = call.ranking
    Card {
        Column(
            modifier = Modifier.padding(18.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Text("Why this call ranks here", fontWeight = FontWeight.Bold)
            Row {
                Text(score.version)
                Spacer(Modifier.weight(1f))
                Text("%.2f".format(score.total), fontWeight = FontWeight.Bold)
            }
            LinearProgressIndicator(
                progress = { score.total.toFloat().coerceIn(0f, 1f) },
                modifier = Modifier.fillMaxWidth(),
            )
            Metric("Bayesian rating", score.bayesianRating)
            Metric("Retention", score.retention)
            Metric("Repeat listeners", score.repeatListeners)
            Metric("Follows", score.followsEarned)
            Metric("Schedule reliability", score.scheduleReliability)
            val penalties = score.moderationPenalty + score.fraudPenalty
            if (penalties > 0) {
                Text(
                    "Trust penalties: ${percent(penalties)}",
                    color = MaterialTheme.colorScheme.error,
                )
            }
        }
    }
}

@Composable
private fun Metric(label: String, value: Double) {
    Row(Modifier.fillMaxWidth()) {
        Text(label)
        Spacer(Modifier.weight(1f))
        Text(percent(value), color = MaterialTheme.colorScheme.onSurfaceVariant)
    }
}

@Composable
private fun HostActions(
    call: Call,
    inviteRole: ParticipantRole,
    onRoleChange: (ParticipantRole) -> Unit,
    inviteToken: String?,
    onCreateInvite: () -> Unit,
) {
    Card {
        Column(
            modifier = Modifier.padding(18.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            Text("Invite someone", fontWeight = FontWeight.Bold)
            Text("Call ID: ${call.id}", style = MaterialTheme.typography.bodySmall)
            Row(
                modifier = Modifier.horizontalScroll(rememberScrollState()),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                listOf(ParticipantRole.LISTENER, ParticipantRole.SPEAKER, ParticipantRole.COHOST)
                    .forEach { role ->
                        FilterChip(
                            selected = role == inviteRole,
                            onClick = { onRoleChange(role) },
                            label = { Text(role.name.lowercase().replaceFirstChar(Char::uppercase)) },
                        )
                    }
            }
            Button(onClick = onCreateInvite) { Text("Create one-use invite") }
            inviteToken?.let {
                Text("Invite token", style = MaterialTheme.typography.labelMedium)
                Text(it, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.primary)
            }
        }
    }
}

@Composable
private fun ListenerActions(
    followed: Boolean,
    rating: Int,
    onRatingChange: (Int) -> Unit,
    onFollow: () -> Unit,
    onRate: () -> Unit,
    onReport: () -> Unit,
    onBlock: () -> Unit,
) {
    Card {
        Column(
            modifier = Modifier.padding(18.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            OutlinedButton(onClick = onFollow, modifier = Modifier.fillMaxWidth()) {
                Text(if (followed) "Following host" else "Follow host")
            }
            Text("Your rating: $rating")
            Slider(
                value = rating.toFloat(),
                onValueChange = { onRatingChange(it.roundToInt().coerceIn(1, 5)) },
                valueRange = 1f..5f,
                steps = 3,
            )
            Button(onClick = onRate, modifier = Modifier.fillMaxWidth()) { Text("Submit rating") }
            HorizontalDivider()
            TextButton(onClick = onReport) { Text("Report call") }
            TextButton(onClick = onBlock) { Text("Block host") }
        }
    }
}

@Composable
private fun CreateCallScreen(model: GuphubViewModel) {
    var title by remember { mutableStateOf("") }
    var description by remember { mutableStateOf("") }
    var privateCall by remember { mutableStateOf(false) }
    var accessCode by remember { mutableStateOf("") }
    var scheduleLater by remember { mutableStateOf(false) }
    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .padding(20.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        OutlinedTextField(
            value = title,
            onValueChange = { title = it },
            label = { Text("Title") },
            modifier = Modifier.fillMaxWidth(),
        )
        OutlinedTextField(
            value = description,
            onValueChange = { description = it },
            label = { Text("Description") },
            modifier = Modifier.fillMaxWidth(),
            minLines = 3,
        )
        ToggleRow("Private call", privateCall) { privateCall = it }
        if (privateCall) {
            OutlinedTextField(
                value = accessCode,
                onValueChange = { accessCode = it },
                label = { Text("Access code (6+ characters)") },
                modifier = Modifier.fillMaxWidth(),
            )
        }
        ToggleRow("Schedule one hour from now", scheduleLater) { scheduleLater = it }
        Button(
            onClick = {
                model.createCall(
                    title = title,
                    description = description,
                    visibility = if (privateCall) CallVisibility.PRIVATE else CallVisibility.PUBLIC,
                    accessCode = accessCode,
                    scheduledAt = if (scheduleLater) Instant.now().plusSeconds(3600).toString() else null,
                )
            },
            modifier = Modifier.fillMaxWidth(),
        ) { Text("Create call") }
    }
}

@Composable
private fun ToggleRow(label: String, checked: Boolean, onChange: (Boolean) -> Unit) {
    Row(
        modifier = Modifier.fillMaxWidth(),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(label, modifier = Modifier.weight(1f))
        Switch(checked = checked, onCheckedChange = onChange)
    }
}

@Composable
private fun PrivateAccessScreen(model: GuphubViewModel) {
    var callId by remember { mutableStateOf("") }
    var accessCode by remember { mutableStateOf("") }
    var inviteToken by remember { mutableStateOf("") }
    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .padding(20.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        Text(
            "Enter the shared call ID and either its access code or one-use invite.",
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )
        OutlinedTextField(
            value = callId,
            onValueChange = { callId = it },
            label = { Text("Call ID") },
            modifier = Modifier.fillMaxWidth(),
        )
        OutlinedTextField(
            value = accessCode,
            onValueChange = { accessCode = it },
            label = { Text("Access code") },
            modifier = Modifier.fillMaxWidth(),
        )
        OutlinedTextField(
            value = inviteToken,
            onValueChange = { inviteToken = it },
            label = { Text("Invite token") },
            modifier = Modifier.fillMaxWidth(),
        )
        Button(
            onClick = { model.joinPrivate(callId, accessCode, inviteToken) },
            modifier = Modifier.fillMaxWidth(),
        ) { Text("Join private call") }
    }
}

@Composable
private fun SettingsScreen(ui: AppUiState, model: GuphubViewModel) {
    var baseUrl by remember { mutableStateOf(ui.baseUrl) }
    LaunchedEffect(ui.baseUrl) { baseUrl = ui.baseUrl }
    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .padding(20.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        Text("Development identity", fontWeight = FontWeight.Bold)
        DevProfile.profiles.forEach { profile ->
            FilterChip(
                selected = profile == ui.profile,
                onClick = { model.selectProfile(profile) },
                label = { Text(profile.name) },
            )
        }
        HorizontalDivider()
        Text("API endpoint", fontWeight = FontWeight.Bold)
        OutlinedTextField(
            value = baseUrl,
            onValueChange = { baseUrl = it },
            label = { Text("API URL") },
            keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Uri),
            modifier = Modifier.fillMaxWidth(),
        )
        Button(onClick = { model.saveBaseUrl(baseUrl) }) { Text("Save endpoint") }
        Text(
            "Emulator default: http://10.0.2.2:8080. A physical phone needs the development machine’s LAN URL. " +
                "This UUID-header identity is debug-only and must not be used for an internet deployment.",
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )
        Text(
            if (BuildConfig.DEBUG) "Debug build" else "Release build",
            style = MaterialTheme.typography.labelSmall,
        )
    }
}

@Composable
private fun LiveRoomScreen(
    ui: AppUiState,
    audio: AudioRoomState,
    onMicrophoneToggle: (Boolean) -> Unit,
    onLeave: () -> Unit,
    onEnd: () -> Unit,
) {
    val call = ui.activeCall ?: return
    val isHost = call.hostId == ui.profile.id
    val canPublish = audio.participantRole != null && audio.participantRole != ParticipantRole.LISTENER
    Column(
        modifier = Modifier
            .fillMaxSize()
            .background(MaterialTheme.colorScheme.background)
            .statusBarsPadding()
            .navigationBarsPadding()
            .padding(24.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.SpaceBetween,
    ) {
        Column(horizontalAlignment = Alignment.CenterHorizontally) {
            Text(
                audio.connection.name.lowercase().replaceFirstChar(Char::uppercase),
                color = MaterialTheme.colorScheme.primary,
                style = MaterialTheme.typography.labelLarge,
            )
            Text(
                call.title,
                style = MaterialTheme.typography.headlineMedium,
                fontWeight = FontWeight.Bold,
                modifier = Modifier.padding(top = 12.dp),
            )
            Text(
                "${audio.participantCount} connected · ${audio.participantRole?.name?.lowercase() ?: "joining"}",
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }
        Column(horizontalAlignment = Alignment.CenterHorizontally) {
            Waveform()
            Text(
                if (audio.microphoneEnabled) "You’re speaking" else if (canPublish) "Microphone muted" else "Listening only",
                modifier = Modifier.padding(top = 16.dp),
            )
        }
        Column(
            modifier = Modifier.fillMaxWidth(),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            if (canPublish) {
                Button(
                    onClick = { onMicrophoneToggle(!audio.microphoneEnabled) },
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Text(if (audio.microphoneEnabled) "Mute microphone" else "Enable microphone")
                }
            }
            OutlinedButton(
                onClick = if (isHost) onEnd else onLeave,
                modifier = Modifier.fillMaxWidth(),
            ) {
                Text(if (isHost) "End call for everyone" else "Leave call")
            }
        }
    }
}

@Composable
private fun Waveform() {
    Row(
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        listOf(44, 72, 104, 64, 88, 48).forEach { height ->
            Box(
                modifier = Modifier
                    .width(12.dp)
                    .height(height.dp)
                    .background(MaterialTheme.colorScheme.secondary, RoundedCornerShape(20.dp)),
            )
        }
    }
}

@Composable
private fun EmptyState() {
    Column(
        modifier = Modifier
            .fillMaxSize()
            .padding(32.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.Center,
    ) {
        CircularProgressIndicator(modifier = Modifier.size(52.dp), strokeWidth = 6.dp)
        Text("No calls yet", style = MaterialTheme.typography.titleLarge, modifier = Modifier.padding(top = 20.dp))
        Text(
            "Start one, open a private call, or retry while the local API is running.",
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            modifier = Modifier.padding(top = 8.dp),
        )
    }
}

private fun hostName(id: String): String =
    DevProfile.profiles.firstOrNull { it.id == id }?.name ?: "Host ${id.take(8)}"

private fun percent(value: Double): String = "${(value.coerceIn(0.0, 1.0) * 100).roundToInt()}%"
