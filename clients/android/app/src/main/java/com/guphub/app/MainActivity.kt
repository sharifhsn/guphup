package com.guphub.app

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.viewModels
import androidx.core.view.WindowCompat
import com.guphub.app.ui.GuphubApp
import com.guphub.app.ui.GuphubTheme

class MainActivity : ComponentActivity() {
    private val model by viewModels<GuphubViewModel> {
        GuphubViewModel.Factory(application)
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        WindowCompat.getInsetsController(window, window.decorView).apply {
            isAppearanceLightStatusBars = false
            isAppearanceLightNavigationBars = false
        }
        setContent {
            GuphubTheme {
                GuphubApp(model = model, audioRoom = model.audioRoom)
            }
        }
    }
}
