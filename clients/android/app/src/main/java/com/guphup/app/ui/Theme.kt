package com.guphup.app.ui

import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color

val GuphupAmber = Color(0xFFFFB648)
val GuphupNavy = Color(0xFF071322)
val GuphupSurface = Color(0xFF102A43)
val GuphupSurfaceRaised = Color(0xFF173A59)
val GuphupCream = Color(0xFFFFF7E7)
val GuphupMuted = Color(0xFFB8C7D9)

private val GuphupColors = darkColorScheme(
    primary = GuphupAmber,
    onPrimary = GuphupNavy,
    secondary = Color(0xFF7DD3FC),
    onSecondary = GuphupNavy,
    background = GuphupNavy,
    onBackground = GuphupCream,
    surface = GuphupSurface,
    onSurface = GuphupCream,
    surfaceVariant = GuphupSurfaceRaised,
    onSurfaceVariant = GuphupMuted,
    error = Color(0xFFFF8A80),
)

@Composable
fun GuphupTheme(content: @Composable () -> Unit) {
    MaterialTheme(colorScheme = GuphupColors, content = content)
}
