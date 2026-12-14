# Shared shortcuts

In Settings → Shared Shortcuts, map a local trigger to keyboard chords executed independently on other computers. Configure mappings on the computer with the physical keyboard; receiving devices do not need identical mappings.

Create up to five named mappings. Each has a trigger, optional Windows and macOS execution chords, a scope (pointer device, all available devices or selected devices), and an option to include this computer. Devices without a chord for their operating system skip that mapping. The receiving switch defaults to enabled and is saved independently on each device.

The default configuration has one disabled, editable Show Desktop example: Ctrl+Alt+Shift+D → Windows Win+D / macOS F11. Windows toggles between the desktop and restored windows. Adjust the macOS chord to match the system's Show Desktop setting. The example can be renamed, repurposed or removed like any other mapping.

## Recording and execution

The native input owner records both triggers and execution chords, preventing existing Oink or system shortcuts such as Win+D and Alt+Tab from running first. Unmodified Escape/Tab cancel recording; Backspace clears the chord. Recording requires active native capture and expires after 60 seconds. Swallowed keys keep their release ownership until all have been released. System secure sequences such as Ctrl+Alt+Del remain system-owned.

Targets are selected when the trigger is pressed. Each target executes once after all trigger keys are released, without changing pointer focus. Holding the trigger does not repeat execution. Offline, paused or unsupported devices are skipped. Requests expire after five seconds; connection changes cancel them, and reconnection never replays them. Network and operating-system scheduling introduce timing differences.

Receiving validates the source and target connection/input instances and filters duplicate requests. Disabling receiving revokes queued remote actions. Execution preserves other keyboard owners' held keys and skips a target if its keyboard remains busy. Application shortcuts act on the target's current application. Windows Win+L uses the native lock operation.

## Manual verification

1. Connect two supported Windows devices and enable receiving. Enable the Show Desktop example on the physical-keyboard device, open windows on both computers, press and release the trigger, and repeat to restore the windows.
2. Record Win+D, Alt+Tab and an existing Oink binding. Recording must update the chord without executing the shortcut. Test cancellation, blur, closing settings and different release orders; normal shortcuts must resume after release.
3. Exercise all three scopes and local inclusion. Disable receiving on one device and verify that only it stops accepting remote actions; restart to check persistence.
4. Create, rename, edit and delete mappings, then save and restart. Check the five-mapping limit and rejection of duplicate triggers, empty names, empty selected targets and missing execution chords.
5. Verify long holds, overlapping triggers, concurrent physical input, pause, reconnect and mixed-version peers. On macOS, verify recording and execution against the actual system shortcut settings.

Automated and cross-compilation checks do not replace native desktop and multi-device testing.
