package com.guphup.app.data

import com.guphup.app.BuildConfig
import java.io.IOException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlinx.serialization.encodeToString
import kotlinx.serialization.json.Json
import okhttp3.MediaType.Companion.toMediaType
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.RequestBody.Companion.toRequestBody

class ApiException(
    val statusCode: Int,
    val errorCode: String?,
    override val message: String,
) : IOException(message)

class GuphupApiClient(
    baseUrl: String = BuildConfig.GUPHUP_API_BASE_URL,
    private val userId: String,
    private val client: OkHttpClient = OkHttpClient(),
    private val json: Json = Json { ignoreUnknownKeys = true; explicitNulls = false },
) {
    private val baseUrl = baseUrl.trimEnd('/')
    private val mediaType = "application/json; charset=utf-8".toMediaType()

    suspend fun calls(): List<Call> = request("GET", "/v1/calls")
    suspend fun call(id: String): Call = request("GET", "/v1/calls/$id")
    suspend fun create(value: CreateCallRequest): Call = request("POST", "/v1/calls", json.encodeToString(value))
    suspend fun start(id: String) = requestUnit("POST", "/v1/calls/$id/start")
    suspend fun createInvite(id: String, role: ParticipantRole): InviteResponse = request("POST", "/v1/calls/$id/invites", json.encodeToString(CreateInviteRequest(role)))
    suspend fun join(id: String, accessCode: String? = null, inviteToken: String? = null): JoinResponse = request("POST", "/v1/calls/$id/join", json.encodeToString(JoinCallRequest(accessCode, inviteToken)))
    suspend fun joinAndLoadCall(
        id: String,
        accessCode: String? = null,
        inviteToken: String? = null,
    ): JoinedCall {
        val grant = join(id, accessCode, inviteToken)
        return JoinedCall(grant = grant, call = call(id))
    }
    suspend fun participation(id: String): ParticipationStatus = request("GET", "/v1/calls/$id/participation")
    suspend fun confirmPresence(id: String) = requestUnit("POST", "/v1/calls/$id/presence")
    suspend fun leave(id: String) = requestUnit("POST", "/v1/calls/$id/leave")
    suspend fun end(id: String) = requestUnit("POST", "/v1/calls/$id/end")
    suspend fun rate(id: String, rating: Int) = requestUnit("POST", "/v1/calls/$id/ratings", json.encodeToString(RatingRequest(rating)))
    suspend fun follow(hostId: String, followed: Boolean) = requestUnit(if (followed) "PUT" else "DELETE", "/v1/hosts/$hostId/follow")
    suspend fun report(id: String, reason: String, details: String? = null) = requestUnit("POST", "/v1/calls/$id/reports", json.encodeToString(ReportRequest(reason, details)))
    suspend fun block(userId: String, blocked: Boolean) = requestUnit(if (blocked) "PUT" else "DELETE", "/v1/users/$userId/block")

    private suspend inline fun <reified T> request(method: String, path: String, body: String? = null): T {
        val responseBody = execute(method, path, body)
        return json.decodeFromString(responseBody)
    }

    private suspend fun requestUnit(method: String, path: String, body: String? = null) {
        execute(method, path, body)
    }

    private suspend fun execute(method: String, path: String, body: String?): String = withContext(Dispatchers.IO) {
        val requestBody = body?.toRequestBody(mediaType)
            ?: if (method == "POST" || method == "PUT" || method == "PATCH") {
                ByteArray(0).toRequestBody(null)
            } else {
                null
            }
        val request = Request.Builder()
            .url("$baseUrl$path")
            .header("Accept", "application/json")
            .header("X-Guphup-Dev-User", userId.lowercase())
            .method(method, requestBody)
            .build()
        client.newCall(request).execute().use { response ->
            val responseBody = response.body.string()
            if (!response.isSuccessful) {
                val detail = runCatching { json.decodeFromString<ErrorBody>(responseBody).error }.getOrNull()
                throw ApiException(response.code, detail?.code, detail?.message ?: responseBody.ifBlank { response.message })
            }
            responseBody
        }
    }
}
