# Data Model

## PostProcessingProvider

Represents a selectable post-processing provider.

- id: string
- name: string
- type: enum (internal, external)
- available: boolean
- reason_unavailable: string | null

## BuildFlagState

Represents whether internal local LLM support is enabled at build time.

- internal_llm_enabled: boolean

## UserPostProcessingSetting

Represents the user's saved post-processing preference.

- provider_id: string
- last_updated_at: datetime
- fallback_provider_id: string | null

## Relationships

- UserPostProcessingSetting.provider_id -> PostProcessingProvider.id
- UserPostProcessingSetting.fallback_provider_id -> PostProcessingProvider.id
