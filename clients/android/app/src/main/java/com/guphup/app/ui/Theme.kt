package com.guphup.app.ui

import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color

val GuphupInk = Color(0xFF153B4D)
val GuphupCanvas = Color(0xFFF5F2E9)
val GuphupSurface = Color(0xFFFFFEFA)
val GuphupMuted = Color(0xFF65747B)

private val GuphupColors = lightColorScheme(
    primary = GuphupInk,
    onPrimary = Color.White,
    secondary = Color(0xFFB85C45),
    onSecondary = Color.White,
    background = GuphupCanvas,
    onBackground = Color(0xFF172126),
    surface = GuphupSurface,
    onSurface = Color(0xFF172126),
    surfaceVariant = Color(0xFFE9E5DA),
    onSurfaceVariant = GuphupMuted,
    error = Color(0xFFB3261E),
)

@Composable
fun GuphupTheme(content: @Composable () -> Unit) {
    MaterialTheme(colorScheme = GuphupColors, content = content)
}
