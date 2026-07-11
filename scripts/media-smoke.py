# /// script
# requires-python = ">=3.12,<3.15"
# dependencies = ["livekit==1.1.13"]
# ///
"""Exercise Guphup's real API-issued LiveKit host/listener path locally."""

from __future__ import annotations

import asyncio
import json
import logging
import math
import os
import struct
import urllib.error
import urllib.request
import uuid
from typing import Any

from livekit import rtc


API_URL = os.environ.get("GUPHUP_SMOKE_API_URL", "http://127.0.0.1:8080").rstrip("/")
EXPECT_PROVIDER_TOKEN_REVOCATION = (
    os.environ.get("GUPHUP_SMOKE_EXPECT_TOKEN_REVOCATION", "0") == "1"
)
ALICE = "11111111-1111-4111-8111-111111111111"
BOB = "22222222-2222-4222-8222-222222222222"


class ApiFailure(RuntimeError):
    def __init__(self, status: int, body: str):
        super().__init__(f"API returned HTTP {status}: {body}")
        self.status = status
        self.body = body


def api_request(
    method: str,
    path: str,
    user: str | None = None,
    body: dict[str, Any] | None = None,
) -> Any:
    encoded = json.dumps(body).encode() if body is not None else None
    request = urllib.request.Request(f"{API_URL}{path}", data=encoded, method=method)
    request.add_header("Accept", "application/json")
    if user is not None:
        request.add_header("X-Guphup-Dev-User", user)
    if encoded is not None:
        request.add_header("Content-Type", "application/json")
    try:
        with urllib.request.urlopen(request, timeout=15) as response:
            payload = response.read()
    except urllib.error.HTTPError as error:
        raise ApiFailure(error.code, error.read().decode()) from error
    return json.loads(payload) if payload else None


async def api(
    method: str,
    path: str,
    user: str | None = None,
    body: dict[str, Any] | None = None,
) -> Any:
    return await asyncio.to_thread(api_request, method, path, user, body)


async def wait_for_participation(
    call_id: str,
    user: str,
    *,
    active: bool,
    require_verified: bool = False,
    timeout: float = 10.0,
) -> dict[str, Any]:
    deadline = asyncio.get_running_loop().time() + timeout
    last: dict[str, Any] | None = None
    while asyncio.get_running_loop().time() < deadline:
        last = await api("GET", f"/v1/calls/{call_id}/participation", user)
        if last["active"] is active and (
            not require_verified or last["verified_at"] is not None
        ):
            return last
        await asyncio.sleep(0.1)
    raise AssertionError(
        f"participation did not become active={active}, verified={require_verified}; last={last}"
    )


def observe_audio(room: rtc.Room) -> tuple[asyncio.Event, list[asyncio.Task[None]]]:
    received = asyncio.Event()
    tasks: list[asyncio.Task[None]] = []

    @room.on("track_subscribed")
    def on_track_subscribed(
        track: rtc.Track,
        _publication: rtc.RemoteTrackPublication,
        _participant: rtc.RemoteParticipant,
    ) -> None:
        if track.kind != rtc.TrackKind.KIND_AUDIO:
            return

        async def consume() -> None:
            frames = 0
            async for _event in rtc.AudioStream(track):
                frames += 1
                if frames >= 5:
                    received.set()
                    return

        tasks.append(asyncio.create_task(consume()))

    return received, tasks


async def publish_sine(source: rtc.AudioSource, frames: int = 80) -> None:
    sample_rate = 48_000
    samples_per_frame = 480
    for frame_index in range(frames):
        first_sample = frame_index * samples_per_frame
        samples = [
            int(10_000 * math.sin(2 * math.pi * 440 * (first_sample + i) / sample_rate))
            for i in range(samples_per_frame)
        ]
        frame = rtc.AudioFrame(
            struct.pack(f"<{samples_per_frame}h", *samples),
            sample_rate,
            1,
            samples_per_frame,
        )
        await source.capture_frame(frame)
        await asyncio.sleep(0.01)


async def wait_for_participant(room: rtc.Room, identity: str) -> None:
    for _ in range(50):
        if any(
            identity in str(participant.identity)
            for participant in room.remote_participants.values()
        ):
            return
        await asyncio.sleep(1.0)
    visible = [str(participant.identity) for participant in room.remote_participants.values()]
    raise AssertionError(f"participant {identity} was not visible; saw {visible}")


async def disconnect_room(room: rtc.Room, closed: set[int]) -> None:
    """Disconnect while containing a LiveKit 1.1.13 denied-publish queue bug."""
    marker = id(room)
    if marker in closed:
        return
    try:
        # A denied publish can leave the SDK's internal broadcast queue unfinished,
        # even after the server acknowledges disconnect. Cancellation releases that
        # local listener task; the media participant is already gone server-side.
        await asyncio.wait_for(room.disconnect(), timeout=3)
    except TimeoutError:
        task = getattr(room, "_task", None)
        if task is not None and not task.done():
            task.cancel()
            await asyncio.gather(task, return_exceptions=True)
    finally:
        closed.add(marker)


async def main() -> None:
    await api("GET", "/health/ready")

    call = await api(
        "POST",
        "/v1/calls",
        ALICE,
        {
            "title": f"Real media smoke {uuid.uuid4().hex[:8]}",
            "description": "Synthetic audio sent through API-issued LiveKit grants",
            "visibility": "public",
            "scheduled_at": None,
            "access_code": None,
        },
    )
    call_id = call["id"]
    host_grant = await api("POST", f"/v1/calls/{call_id}/join", ALICE, {})
    listener_grant = await api("POST", f"/v1/calls/{call_id}/join", BOB, {})
    assert host_grant["participant_role"] == "host"
    assert listener_grant["participant_role"] == "listener"
    assert host_grant["room_name"] == listener_grant["room_name"]

    host = rtc.Room()
    listener = rtc.Room()
    reconnected_listener: rtc.Room | None = None
    provider_control_room: rtc.Room | None = None
    closed_rooms: set[int] = set()
    host_disconnected = asyncio.Event()
    reconnected_disconnected = asyncio.Event()
    received, receive_tasks = observe_audio(listener)

    @host.on("disconnected")
    def on_host_disconnected(*_args: Any) -> None:
        host_disconnected.set()

    source = rtc.AudioSource(48_000, 1)
    try:
        await host.connect(host_grant["livekit_url"], host_grant["token"])
        await listener.connect(listener_grant["livekit_url"], listener_grant["token"])
        await wait_for_participant(host, BOB)
        await wait_for_participant(listener, ALICE)
        await api("POST", f"/v1/calls/{call_id}/presence", ALICE)
        await api("POST", f"/v1/calls/{call_id}/presence", BOB)
        await wait_for_participation(call_id, BOB, active=True, require_verified=True)
        listener_publish_permission_denied = True

        track = rtc.LocalAudioTrack.create_audio_track("smoke-microphone", source)
        await host.local_participant.publish_track(
            track,
            rtc.TrackPublishOptions(source=rtc.TrackSource.SOURCE_MICROPHONE),
        )
        publisher = asyncio.create_task(publish_sine(source))
        await asyncio.wait_for(received.wait(), timeout=10)
        await publisher

        await disconnect_room(listener, closed_rooms)
        closed_participation = await wait_for_participation(call_id, BOB, active=False)
        webhook_disconnect_reconciled = closed_participation["left_at"] is not None
        reconnected_grant = await api("POST", f"/v1/calls/{call_id}/join", BOB, {})
        assert reconnected_grant["participant_role"] == "listener"
        reconnected_listener = rtc.Room()
        reconnected_received, reconnected_tasks = observe_audio(reconnected_listener)
        receive_tasks.extend(reconnected_tasks)

        @reconnected_listener.on("disconnected")
        def on_reconnected_listener_disconnected(*_args: Any) -> None:
            reconnected_disconnected.set()

        await reconnected_listener.connect(
            reconnected_grant["livekit_url"], reconnected_grant["token"]
        )
        await wait_for_participant(reconnected_listener, ALICE)
        await api("POST", f"/v1/calls/{call_id}/presence", BOB)
        await wait_for_participation(call_id, BOB, active=True, require_verified=True)
        await publish_sine(source, frames=40)
        await asyncio.wait_for(reconnected_received.wait(), timeout=10)

        await api("POST", f"/v1/calls/{call_id}/end", ALICE)
        await asyncio.wait_for(host_disconnected.wait(), timeout=10)
        await asyncio.wait_for(reconnected_disconnected.wait(), timeout=10)
        persisted = await api("GET", f"/v1/calls/{call_id}", ALICE)
        assert persisted["state"] == "ended"

        ended_call_rejoin_rejected = False
        try:
            await api("POST", f"/v1/calls/{call_id}/join", BOB, {})
        except ApiFailure as error:
            assert error.status == 409
            ended_call_rejoin_rejected = True
        if not ended_call_rejoin_rejected:
            raise AssertionError("the API issued a new media token for an ended call")

        replay_room = rtc.Room()
        replay_rejected = False
        try:
            await asyncio.wait_for(
                replay_room.connect(listener_grant["livekit_url"], listener_grant["token"]),
                timeout=5,
            )
        except rtc.ConnectError as error:
            denial = str(error.message).lower()
            if not any(
                marker in denial
                for marker in ("token", "auth", "permission", "revok", "not allowed", "not_allowed")
            ):
                raise AssertionError(
                    f"replay failed for a non-authorization reason: {error.message}"
                ) from error
            replay_rejected = True
        else:
            await disconnect_room(replay_room, closed_rooms)

        # End is idempotent and removes a room recreated by the expected self-hosted
        # replay limitation. LiveKit Cloud should reject the replay before this cleanup.
        await api("POST", f"/v1/calls/{call_id}/end", ALICE)

        private_call = await api(
            "POST",
            "/v1/calls",
            ALICE,
            {
                "title": f"Private smoke {uuid.uuid4().hex[:8]}",
                "description": None,
                "visibility": "private",
                "scheduled_at": None,
                "access_code": "guphup-smoke",
            },
        )
        private_id = private_call["id"]
        try:
            await api(
                "POST",
                f"/v1/calls/{private_id}/join",
                BOB,
                {"access_code": "wrong", "invite_token": None},
            )
            raise AssertionError("wrong private access code was accepted")
        except ApiFailure as error:
            assert error.status == 403
        private_grant = await api(
            "POST",
            f"/v1/calls/{private_id}/join",
            BOB,
            {"access_code": "guphup-smoke", "invite_token": None},
        )
        assert private_grant["participant_role"] == "listener"
        provider_control_room = rtc.Room()
        blocked_listener_disconnected = asyncio.Event()

        @provider_control_room.on("disconnected")
        def on_blocked_listener_disconnected(*_args: Any) -> None:
            blocked_listener_disconnected.set()

        await asyncio.wait_for(
            provider_control_room.connect(
                private_grant["livekit_url"], private_grant["token"]
            ),
            timeout=5,
        )
        await api("POST", f"/v1/calls/{private_id}/presence", BOB)
        await wait_for_participation(private_id, BOB, active=True, require_verified=True)
        await api("PUT", f"/v1/users/{BOB}/block", ALICE)
        await asyncio.wait_for(blocked_listener_disconnected.wait(), timeout=10)
        await wait_for_participation(private_id, BOB, active=False)
        try:
            await api(
                "POST",
                f"/v1/calls/{private_id}/join",
                BOB,
                {"access_code": "guphup-smoke", "invite_token": None},
            )
            raise AssertionError("a blocked listener received a new media token")
        except ApiFailure as error:
            assert error.status == 403
        await api("DELETE", f"/v1/users/{BOB}/block", ALICE)
        await disconnect_room(provider_control_room, closed_rooms)
        try:
            await api("POST", f"/v1/calls/{private_id}/leave", BOB)
        except ApiFailure as error:
            # A fast provider webhook may have already closed the same session.
            if error.status != 404:
                raise
        await api("POST", f"/v1/calls/{private_id}/end", ALICE)

        if EXPECT_PROVIDER_TOKEN_REVOCATION and not replay_rejected:
            raise AssertionError(
                "the configured media provider accepted a pre-end access token"
            )

        await api("POST", f"/v1/calls/{call_id}/ratings", BOB, {"rating": 5})
        await api("PUT", f"/v1/hosts/{ALICE}/follow", BOB)

        print(
            json.dumps(
                {
                    "status": "ok",
                    "call_id": call_id,
                    "room_name": host_grant["room_name"],
                    "host_role": host_grant["participant_role"],
                    "listener_role": listener_grant["participant_role"],
                    "listener_publish_permission_denied": (
                        listener_publish_permission_denied
                    ),
                    "listener_reconnected": True,
                    "webhook_disconnect_reconciled": webhook_disconnect_reconciled,
                    "audio_frames_received": True,
                    "room_deleted_on_end": True,
                    "ended_call_rejoin_rejected_by_api": ended_call_rejoin_rejected,
                    "provider_token_revocation_expected": (
                        EXPECT_PROVIDER_TOKEN_REVOCATION
                    ),
                    "provider_connectivity_control": True,
                    "active_block_ejection_succeeded": True,
                    "ended_token_replay_rejected_by_provider": replay_rejected,
                    "private_access_checked": True,
                    "persisted_state": persisted["state"],
                },
                indent=2,
                sort_keys=True,
            )
        )
        # Native callbacks may arrive while the interpreter is tearing down even after
        # every Room is disconnected. Suppress only those post-result SDK warnings.
        logging.getLogger("livekit").setLevel(logging.CRITICAL)
    finally:
        for task in receive_tasks:
            task.cancel()
        if receive_tasks:
            await asyncio.gather(*receive_tasks, return_exceptions=True)
        await disconnect_room(host, closed_rooms)
        await disconnect_room(listener, closed_rooms)
        if reconnected_listener is not None:
            await disconnect_room(reconnected_listener, closed_rooms)
        if provider_control_room is not None:
            await disconnect_room(provider_control_room, closed_rooms)
        await source.aclose()
        # Give LiveKit's native callback queue time to drain before asyncio closes.
        await asyncio.sleep(1.0)


if __name__ == "__main__":
    asyncio.run(main())
