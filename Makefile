SHELL := /usr/bin/env bash
.DEFAULT_GOAL := help
COMPOSE := docker compose --env-file .env -f infrastructure/compose.yaml
ANDROID_SDK_ROOT ?= $(shell if [ -d "$$HOME/Library/Android/sdk" ]; then printf '%s' "$$HOME/Library/Android/sdk"; elif [ -d /opt/homebrew/share/android-commandlinetools ]; then printf '%s' /opt/homebrew/share/android-commandlinetools; fi)
GUPHUB_ANDROID_API_URL ?= http://10.0.2.2:8080

.PHONY: help doctor local local-lan bootstrap infra-up infra-down migrate dev test check verify contract-check media-smoke ios-project ios-check android-check android-install android-device-preflight android-device-install galaxy-preflight galaxy-install prototype-web

help:
	@printf '%s\n' 'doctor local local-lan bootstrap infra-up infra-down migrate dev test check verify contract-check media-smoke ios-project ios-check android-check android-install android-device-preflight android-device-install prototype-web'

doctor:
	bash scripts/doctor.sh

local:
	bash scripts/init-env.sh
	$(COMPOSE) --profile local-media up -d --build db livekit-local api
	$(COMPOSE) run --rm --no-deps --entrypoint /usr/local/bin/seed api

local-lan:
	bash scripts/local-lan.sh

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
	set -a; . ./.env; set +a; cargo run --manifest-path backend/Cargo.toml --bin guphub-control-plane

test:
	bash scripts/init-env.sh
	set -a; . ./.env; set +a; TEST_DATABASE_URL="$$DATABASE_URL" cargo test --manifest-path backend/Cargo.toml --all-targets

check: contract-check
	cargo fmt --manifest-path backend/Cargo.toml --all -- --check
	cargo clippy --manifest-path backend/Cargo.toml --all-targets --all-features -- -D warnings
	$(MAKE) test

verify: doctor local check media-smoke ios-check android-check

contract-check:
	bash scripts/contract-check.sh

media-smoke:
	uv run --script scripts/media-smoke.py

ios-project:
	cd clients/ios && xcodegen generate

ios-check: ios-project
	xcodebuild -quiet -project clients/ios/Guphub.xcodeproj -scheme Guphub -destination 'generic/platform=iOS' CODE_SIGNING_ALLOWED=NO build

android-check:
	cd clients/android && ANDROID_SDK_ROOT="$(ANDROID_SDK_ROOT)" ./gradlew testDebugUnitTest lintDebug assembleDebug

android-install:
	cd clients/android && ANDROID_SDK_ROOT="$(ANDROID_SDK_ROOT)" ./gradlew -PguphubApiBaseUrl="$(GUPHUB_ANDROID_API_URL)" installDebug

android-device-preflight:
	ANDROID_SDK_ROOT="$(ANDROID_SDK_ROOT)" bash scripts/android-device-smoke.sh --preflight

android-device-install:
	ANDROID_SDK_ROOT="$(ANDROID_SDK_ROOT)" bash scripts/android-device-smoke.sh

galaxy-preflight: android-device-preflight

galaxy-install: android-device-install

prototype-web:
	cd prototype/expo && npm run web
