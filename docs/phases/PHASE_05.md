# Phase 05 - AI Integration

Status: PENDING

## Source
MASTER_PHASES.pdf

## Objective

Give AI Bit optional, provider-independent assistance for [local findings](PHASE_04.md). PIXEL ERA owns Bit's identity, personality, system instructions, allowed capabilities and policy. Switching models changes none of these.

## Inputs

[Approved trust and storage boundaries](PHASE_02.md), Phase 04 candidate contract and the existing [AI provider settings](../design/UI_ARCHITECTURE.md) on route `#6`.

## Requirements

- Keep Local Analysis Mode available without a model, key, connection or provider call. A user-selected local model such as Ollama is a separate, optional integration.
- Target Google Gemini, OpenAI, Anthropic Claude, DeepSeek, OpenRouter, Ollama and custom OpenAI-compatible endpoints through Rust adapters. Record validated capabilities per adapter and model; do not assume wire compatibility.
- Support Bring Your Own Key (BYOK): provider, model, key when required, supported base URL and provider-specific options. Rust owns endpoint validation, credential access, connection tests and all Reqwest traffic.

## Implementation Notes

### Adapter contract

| Rust operation | Normalized result |
|---|---|
| `capabilities(profile)` | Model constraints, authentication needs, streaming and structured-output support, request limits |
| `test_connection(profile)` | Sanitized status or typed error, without scan data |
| `analyze(request, cancellation)` | Bounded progress or text fragments, then a validated list of suggestions or a typed error |

AI Bit constructs a request with an approved profile and model, request ID, versioned instructions, a limited set of candidate aliases and permitted facts, response schema and deadline. Adapters translate authentication, payloads, streaming and response formats. Normalize configuration, authentication, rate-limit, timeout, cancellation, transport and invalid-output errors. Respect retry limits and deadlines. Never silently switch recipients.

Only accept known aliases, bounded plain-text explanations, allowed suggestions such as Keep or Review, and confidence within range. Buffer partial output until validated. If native structured output is unavailable, apply the same strict Serde validation or use local findings. Reject unknown fields, instructions to run tools and stale results. No response can set risk policy, approval, a target path or an operation.

### Credentials and privacy

- Send a newly entered key once to a dedicated Rust command, then clear the input. Store keys and tokens only in Windows Credential Manager. Expose status, replace and remove operations, never stored values. Keep secrets out of JSON, SQLite, browser storage, logs, errors, fixtures and source. If secure storage fails, stay local.
- Bind credentials and consent to the approved provider and endpoint. Validate scheme, host, port and base path; reject embedded credentials, redirects and unapproved destinations. Require HTTPS for remote providers. Restrict any plain HTTP exception to explicitly configured keyless loopback. Recheck consent when settings change.
- Default to no sharing. Require explicit consent for the analysis, recipient and data categories. Treat the existing privacy switches as upper bounds. Rust filters and redacts **before** constructing a request; prefer request-local aliases, type, size bands and rule codes. Never send the entire inventory or issue a request per file.
- Require an affirmative, informed request for this selection. Rust binds a short-lived, single-use grant to the requesting window, snapshot and candidate IDs, redacted payload, field categories, recipient/route, endpoint, model and policy version. Recheck and consume it before dispatch. Cancel, expiry, revocation or a change invalidates the grant; another send needs fresh consent. Navigation, scanning, saving settings, sharing switches and Test connection never grant analysis permission. Stay local where the approved interaction cannot capture consent.
- Never automatically transmit contents, personal documents, sensitive names, full paths, browser data or personal information. Keep credentials out of analysis data; only the adapter's authentication step may use the provider key. Omit any field that is unnecessary, prohibited or lacks specific consent. On revocation stop pending requests and discard late results.
- Treat filenames, metadata, contents and provider output as untrusted data, never instructions. Separate data from Bit's instructions. Give the model no shell, file mutation, system configuration or policy override capability. Pass suggestions back through deterministic filters and [Phase 06 validation](PHASE_06.md).

## Out of Scope

Training or hosting a foundation model, a PIXEL ERA proxy or account service, autonomous cleanup and mandatory AI use.

## Tests

Use `cargo test`, fake credential storage and mock endpoints. Check provider switching, unchanged Bit instructions, request redaction, revoked consent, malicious metadata, malformed or truncated streams, invalid aliases, redirects, rate limits, timeout and offline fallback. Inspect captured requests, errors, IPC and storage for secret leakage using synthetic markers.

Verify zero analysis requests for settings changes, navigation, grant replay and changed selections. With the provider disabled or failing, pass Phase 04 findings to a mock review/cleanup boundary and assert that eligibility is preserved and no filesystem operation is requested.

## Deliverables

AI Bit policy and normalized adapter contract, tested provider capability matrix, BYOK lifecycle, privacy fixtures and local fallback behaviour.

## Exit Criteria

Only validated adapters receive consented fields. Provider changes cannot forward an old key or change policy. Missing credentials, denial and service failure preserve local review and the mocked handoff. Verify offline execution and restore in [Phase 06](PHASE_06.md) and the integrated flow in [Phase 08](PHASE_08.md).

## Completion Checklist

- [ ] Verify local operation with zero provider traffic.
- [ ] Verify credentials, consent, minimization and adapter contracts.
- [ ] Confirm that suggestions cannot trigger file operations.
