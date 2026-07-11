package com.guphup.app

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.viewModels
import androidx.core.view.WindowCompat
import com.guphup.app.ui.GuphupApp
import com.guphup.app.ui.GuphupTheme

class MainActivity : ComponentActivity() {
    private val model by viewModels<GuphupViewModel> {
        GuphupViewModel.Factory(application)
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        WindowCompat.getInsetsController(window, window.decorView).apply {
            isAppearanceLightStatusBars = false
            isAppearanceLightNavigationBars = false
        }
        setContent {
            GuphupTheme {
                GuphupApp(model = model, audioRoom = model.audioRoom)
            }
        }
    }
}
