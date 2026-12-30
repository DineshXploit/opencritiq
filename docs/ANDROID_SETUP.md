# Android Setup

1. Install **Android SDK Platform-Tools** so `adb` is on `PATH`.
2. Enable **USB Debugging** on your device or start an Android Emulator.
3. Verify connectivity with `adb devices -l`.
4. Optional: install `scrcpy` for live screen mirroring and Appium + UiAutomator2 for extended automation.
5. Hardware integration tests require a connected physical device or running emulator; CI uses `MockPlatformAdapter`.
