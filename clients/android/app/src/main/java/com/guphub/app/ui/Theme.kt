package com.guphub.app.ui

import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color

val GuphubInk = Color(0xFF153B4D)
val GuphubCanvas = Color(0xFFF5F2E9)
val GuphubSurface = Color(0xFFFFFEFA)
val GuphubMuted = Color(0xFF65747B)

private val GuphubColors = lightColorScheme(
    primary = GuphubInk,
    onPrimary = Color.White,
    secondary = Color(0xFFB85C45),
    onSecondary = Color.White,
    background = GuphubCanvas,
    onBackground = Color(0xFF172126),
    surface = GuphubSurface,
    onSurface = Color(0xFF172126),
    surfaceVariant = Color(0xFFE9E5DA),
    onSurfaceVariant = GuphubMuted,
    error = Color(0xFFB3261E),
)

@Composable
fun GuphubTheme(content: @Composable () -> Unit) {
    MaterialTheme(colorScheme = GuphubColors, content = content)
}
