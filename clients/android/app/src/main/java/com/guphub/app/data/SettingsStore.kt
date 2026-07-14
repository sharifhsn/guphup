package com.guphub.app.data

import android.content.Context
import com.guphub.app.BuildConfig
import androidx.datastore.preferences.core.edit
import androidx.datastore.preferences.core.stringPreferencesKey
import androidx.datastore.preferences.preferencesDataStore
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.map

private val Context.guphubDataStore by preferencesDataStore(name = "guphub_settings")

class SettingsStore(private val context: Context) {
    val selectedProfileId: Flow<String> = context.guphubDataStore.data.map { preferences ->
        preferences[SELECTED_PROFILE_ID] ?: DevProfile.default.id
    }
    val baseUrl: Flow<String> = context.guphubDataStore.data.map { preferences ->
        preferences[BASE_URL] ?: BuildConfig.GUPHUB_API_BASE_URL
    }

    suspend fun selectProfile(profileId: String) {
        require(DevProfile.profiles.any { it.id == profileId }) { "Unknown development profile" }
        context.guphubDataStore.edit { it[SELECTED_PROFILE_ID] = profileId }
    }

    suspend fun setBaseUrl(value: String) {
        val normalized = value.trim().trimEnd('/')
        require(normalized.startsWith("http://") || normalized.startsWith("https://")) {
            "API URL must start with http:// or https://"
        }
        context.guphubDataStore.edit { it[BASE_URL] = normalized }
    }

    private companion object {
        val SELECTED_PROFILE_ID = stringPreferencesKey("selected_profile_id")
        val BASE_URL = stringPreferencesKey("base_url")
    }
}
