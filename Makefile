SHELL := /usr/bin/env bash
.DEFAULT_GOAL := help
COMPOSE := docker compose --env-file .env -f infrastructure/compose.yaml
ANDROID_SDK_ROOT ?= /opt/homebrew/share/android-commandlinetools
GUPHUP_ANDROID_API_URL ?= http://10.0.2.2:8080

.PHONY: help local bootstrap infra-up infra-down migrate dev test check contract-check media-smoke ios-project ios-check android-check android-install galaxy-preflight galaxy-install prototype-web

help:
	@printf '%s\n' 'local bootstrap infra-up infra-down migrate dev test check contract-check media-smoke ios-project ios-check android-check android-install galaxy-preflight galaxy-install prototype-web'

local:
	bash scripts/init-env.sh
	$(COMPOSE) --profile local-media up -d --build db livekit-local api
	$(COMPOSE) run --rm --no-deps --entrypoint /usr/local/bin/seed api

bootstrap:
	bash scripts/init-env.sh
	$(COMPOSE) --profile local-media up -d db livekit-local
	$(COMPOSE) run --rm migrate
	$(COMPOSE) run --rm --no-deps --entrypoint /usr/local/bin/seed api

infra-up:
	$(COMPOSE) --profile local-media up -d --build

infra-down:
	$(COMPOSE) down

migrate:
	$(COMPOSE) run --rm migrate

dev:
	bash scripts/init-env.sh
	set -a; . ./.env; set +a; cargo run --manifest-path backend/Cargo.toml --bin guphup-control-plane

test:
	bash scripts/init-env.sh
	set -a; . ./.env; set +a; TEST_DATABASE_URL="$$DATABASE_URL" cargo test --manifest-path backend/Cargo.toml --all-targets

check: contract-check
	cargo fmt --manifest-path backend/Cargo.toml --all -- --check
	cargo clippy --manifest-path backend/Cargo.toml --all-targets --all-features -- -D warnings
	$(MAKE) test

contract-check:
	bash scripts/contract-check.sh

media-smoke:
	uv run --script scripts/media-smoke.py

ios-project:
	cd clients/ios && xcodegen generate

ios-check: ios-project
	xcodebuild -quiet -project clients/ios/Guphup.xcodeproj -scheme Guphup -destination 'generic/platform=iOS' CODE_SIGNING_ALLOWED=NO build

android-check:
	cd clients/android && ANDROID_SDK_ROOT="$(ANDROID_SDK_ROOT)" ./gradlew testDebugUnitTest lintDebug assembleDebug

android-install:
	cd clients/android && ANDROID_SDK_ROOT="$(ANDROID_SDK_ROOT)" ./gradlew -PguphupApiBaseUrl="$(GUPHUP_ANDROID_API_URL)" installDebug

galaxy-preflight:
	ANDROID_SDK_ROOT="$(ANDROID_SDK_ROOT)" bash scripts/android-device-smoke.sh --preflight

galaxy-install:
	ANDROID_SDK_ROOT="$(ANDROID_SDK_ROOT)" bash scripts/android-device-smoke.sh

prototype-web:
	cd prototype/expo && npm run web
