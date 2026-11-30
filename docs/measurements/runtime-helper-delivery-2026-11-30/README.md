# Interrupted production jobs before the successful delivery

These are the original attempt-1 records for PR #286's two interrupted macOS
gates. They establish no passing native coverage. Both jobs subsequently passed
on the unchanged source; the [delivery receipt](../../development-receipts-2026-11-30.md#pr-286-delivery)
records all final gates and the verified merge.

Regular Intel job `142067050751` was cancelled during native testing. Its complete
199,997-byte log contains no failed test assertion; later artifact uploads report
DNS errors (`ENOTFOUND`). The cause of cancellation itself is not established.
ARM ownership job `142067051040` never ran any steps: GitHub's annotations record
hosted-runner acquisition failure and ARM macOS capacity constraints.

The compressed job JSON, annotations and Intel log preserve the original bytes.
They were retained under the local guard (0.22 s CPU, 2.45 s elapsed). Retried
Intel job `142135176862` and ARM ownership job `142135177341` pass in production
run `46480742014`, attempt 2, at source
`0905f4cf2e806e1817680adb182910147b13ff31`. Seven other successful production
results carry forward from attempt 1; no native census or accepted timing
measurement was repeated.
