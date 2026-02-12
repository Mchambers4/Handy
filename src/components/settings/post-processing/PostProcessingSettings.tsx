import React, { useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { RefreshCcw } from "lucide-react";
import { commands } from "@/bindings";

import { Alert } from "../../ui/Alert";
import { SettingContainer, SettingsGroup, Textarea } from "@/components/ui";
import { Button } from "../../ui/Button";
import { ResetButton } from "../../ui/ResetButton";
import { ToggleSwitch } from "../../ui/ToggleSwitch";

import { ProviderSelect } from "../PostProcessingSettingsApi/ProviderSelect";
import { BaseUrlField } from "../PostProcessingSettingsApi/BaseUrlField";
import { ApiKeyField } from "../PostProcessingSettingsApi/ApiKeyField";
import { ModelSelect } from "../PostProcessingSettingsApi/ModelSelect";
import { usePostProcessProviderState } from "../PostProcessingSettingsApi/usePostProcessProviderState";
import { useSettings } from "../../../hooks/useSettings";

const DisabledNotice: React.FC<{ children: React.ReactNode }> = ({
  children,
}) => (
  <div className="p-4 bg-mid-gray/5 rounded-lg border border-mid-gray/20">
    <p className="text-sm text-mid-gray">{children}</p>
  </div>
);

const PostProcessingSettingsApiComponent: React.FC = () => {
  const { t } = useTranslation();
  const state = usePostProcessProviderState();

  if (!state.enabled) {
    return (
      <DisabledNotice>
        {t("settings.postProcessing.disabledNotice")}
      </DisabledNotice>
    );
  }

  return (
    <>
      {state.internalUnavailable ? (
        <Alert variant="warning" contained>
          {t("settings.postProcessing.api.provider.internalUnavailableNotice")}
        </Alert>
      ) : null}
      <SettingContainer
        title={t("settings.postProcessing.api.provider.title")}
        description={t("settings.postProcessing.api.provider.description")}
        descriptionMode="tooltip"
        layout="horizontal"
        grouped={true}
      >
        <div className="flex items-center gap-2">
          <ProviderSelect
            options={state.providerOptions}
            value={state.selectedProviderId}
            onChange={state.handleProviderSelect}
          />
        </div>
      </SettingContainer>

      {state.isAppleProvider ? (
        state.appleIntelligenceUnavailable ? (
          <Alert variant="error" contained>
            {t("settings.postProcessing.api.appleIntelligence.unavailable")}
          </Alert>
        ) : null
      ) : state.isInternalProvider ? null : (
        <>
          {state.selectedProvider?.id === "custom" && (
            <SettingContainer
              title={t("settings.postProcessing.api.baseUrl.title")}
              description={t("settings.postProcessing.api.baseUrl.description")}
              descriptionMode="tooltip"
              layout="horizontal"
              grouped={true}
            >
              <div className="flex items-center gap-2">
                <BaseUrlField
                  value={state.baseUrl}
                  onBlur={state.handleBaseUrlChange}
                  placeholder={t(
                    "settings.postProcessing.api.baseUrl.placeholder",
                  )}
                  disabled={state.isBaseUrlUpdating}
                  className="min-w-[380px]"
                />
              </div>
            </SettingContainer>
          )}

          <SettingContainer
            title={t("settings.postProcessing.api.apiKey.title")}
            description={t("settings.postProcessing.api.apiKey.description")}
            descriptionMode="tooltip"
            layout="horizontal"
            grouped={true}
          >
            <div className="flex items-center gap-2">
              <ApiKeyField
                value={state.apiKey}
                onBlur={state.handleApiKeyChange}
                placeholder={t(
                  "settings.postProcessing.api.apiKey.placeholder",
                )}
                disabled={state.isApiKeyUpdating}
                className="min-w-[320px]"
              />
            </div>
          </SettingContainer>
        </>
      )}

      {!state.isAppleProvider && !state.isInternalProvider && (
        <SettingContainer
          title={t("settings.postProcessing.api.model.title")}
          description={
            state.isCustomProvider
              ? t("settings.postProcessing.api.model.descriptionCustom")
              : t("settings.postProcessing.api.model.descriptionDefault")
          }
          descriptionMode="tooltip"
          layout="stacked"
          grouped={true}
        >
          <div className="flex items-center gap-2">
            <ModelSelect
              value={state.model}
              options={state.modelOptions}
              disabled={state.isModelUpdating}
              isLoading={state.isFetchingModels}
              placeholder={
                state.modelOptions.length > 0
                  ? t(
                      "settings.postProcessing.api.model.placeholderWithOptions",
                    )
                  : t("settings.postProcessing.api.model.placeholderNoOptions")
              }
              onSelect={state.handleModelSelect}
              onCreate={state.handleModelCreate}
              onBlur={() => {}}
              className="flex-1 min-w-[380px]"
            />
            <ResetButton
              onClick={state.handleRefreshModels}
              disabled={state.isFetchingModels}
              ariaLabel={t("settings.postProcessing.api.model.refreshModels")}
              className="flex h-10 w-10 items-center justify-center"
            >
              <RefreshCcw
                className={`h-4 w-4 ${state.isFetchingModels ? "animate-spin" : ""}`}
              />
            </ResetButton>
          </div>
        </SettingContainer>
      )}
    </>
  );
};

const MAX_PROMPT_LENGTH = 8000;

const PROMPT_DEFS = [
  {
    id: "cleanup",
    name: "Cleanup",
    titleKey: "settings.postProcessing.prompts.cleanup.title",
    descriptionKey: "settings.postProcessing.prompts.cleanup.description",
    placeholderKey: "settings.postProcessing.prompts.cleanup.placeholder",
    toggleSettingKey: "post_process_cleanup_enabled" as const,
    toggleLabelKey: "settings.postProcessing.prompts.cleanup.toggle.label",
    toggleDescriptionKey:
      "settings.postProcessing.prompts.cleanup.toggle.description",
  },
  {
    id: "qa",
    name: "Q&A",
    titleKey: "settings.postProcessing.prompts.qa.title",
    descriptionKey: "settings.postProcessing.prompts.qa.description",
    placeholderKey: "settings.postProcessing.prompts.qa.placeholder",
    toggleSettingKey: "post_process_qa_enabled" as const,
    toggleLabelKey: "settings.postProcessing.prompts.qa.toggle.label",
    toggleDescriptionKey: "settings.postProcessing.prompts.qa.toggle.description",
  },
  {
    id: "report",
    name: "Report",
    titleKey: "settings.postProcessing.prompts.report.title",
    descriptionKey: "settings.postProcessing.prompts.report.description",
    placeholderKey: "settings.postProcessing.prompts.report.placeholder",
  },
];

const PostProcessingSettingsPromptsComponent: React.FC = () => {
  const { t } = useTranslation();
  const { getSetting, refreshSettings, updateSetting, isUpdating } = useSettings();
  const [drafts, setDrafts] = useState<Record<string, string>>({});
  const [errors, setErrors] = useState<Record<string, string | null>>({});
  const [isSaving, setIsSaving] = useState<Record<string, boolean>>({});

  const enabled = getSetting("post_process_enabled") || false;
  const prompts = getSetting("post_process_prompts") || [];
  const promptLookup = useMemo(() => {
    const byId = new Map<string, (typeof prompts)[number]>();
    const byName = new Map<string, (typeof prompts)[number]>();
    prompts.forEach((prompt) => {
      byId.set(prompt.id, prompt);
      byName.set(prompt.name.toLowerCase(), prompt);
    });
    return { byId, byName };
  }, [prompts]);

  useEffect(() => {
    setDrafts((prev) => {
      const next = { ...prev };
      PROMPT_DEFS.forEach((def) => {
        const prompt =
          promptLookup.byId.get(def.id) ||
          promptLookup.byName.get(def.name.toLowerCase());
        const nextValue = prompt?.prompt ?? "";
        if (!prev[def.id] || prev[def.id].trim() === nextValue.trim()) {
          next[def.id] = nextValue;
        }
      });
      return next;
    });
  }, [promptLookup]);

  const validatePrompt = (value: string): string | null => {
    const trimmed = value.trim();
    if (!trimmed) {
      return t("settings.postProcessing.prompts.errors.empty");
    }
    if (trimmed.length > MAX_PROMPT_LENGTH) {
      return t("settings.postProcessing.prompts.errors.tooLong", {
        max: MAX_PROMPT_LENGTH,
      });
    }
    return null;
  };

  const handleSave = async (promptId: string, name: string) => {
    const value = drafts[promptId] ?? "";
    const error = validatePrompt(value);
    setErrors((prev) => ({ ...prev, [promptId]: error }));
    if (error) return;

    const prompt =
      promptLookup.byId.get(promptId) ||
      promptLookup.byName.get(name.toLowerCase());
    if (!prompt) {
      setErrors((prev) => ({
        ...prev,
        [promptId]: t("settings.postProcessing.prompts.errors.missing"),
      }));
      return;
    }

    setIsSaving((prev) => ({ ...prev, [promptId]: true }));
    try {
      await commands.updatePostProcessPrompt(
        prompt.id,
        prompt.name,
        value.trim(),
      );
      await refreshSettings();
    } catch (error) {
      console.error("Failed to update prompt:", error);
    } finally {
      setIsSaving((prev) => ({ ...prev, [promptId]: false }));
    }
  };

  if (!enabled) {
    return (
      <DisabledNotice>
        {t("settings.postProcessing.disabledNotice")}
      </DisabledNotice>
    );
  }

  return (
    <div className="space-y-4">
      {PROMPT_DEFS.map((def) => {
        const prompt =
          promptLookup.byId.get(def.id) ||
          promptLookup.byName.get(def.name.toLowerCase());
        const draftValue = drafts[def.id] ?? prompt?.prompt ?? "";
        const originalValue = prompt?.prompt ?? "";
        const isDirty = draftValue.trim() !== originalValue.trim();
        const error = errors[def.id] ?? null;
        const saving = isSaving[def.id] ?? false;
        const isToggleEnabled = def.toggleSettingKey
          ? (getSetting(def.toggleSettingKey) ?? true)
          : true;

        return (
          <div key={def.id} className="space-y-3">
            {def.toggleSettingKey ? (
              <ToggleSwitch
                checked={isToggleEnabled}
                onChange={(checked) =>
                  updateSetting(def.toggleSettingKey!, checked)
                }
                isUpdating={isUpdating(def.toggleSettingKey)}
                label={
                  t(def.toggleLabelKey!, {
                    defaultValue: `${def.name} step`,
                  })
                }
                description={
                  t(def.toggleDescriptionKey!, {
                    defaultValue: `Enable the ${def.name} step in the post-processing pipeline.`,
                  })
                }
                descriptionMode="tooltip"
                grouped={true}
              />
            ) : null}
            <SettingContainer
              title={t(def.titleKey)}
              description={t(def.descriptionKey)}
              descriptionMode="tooltip"
              layout="stacked"
              grouped={true}
            >
              <div className="space-y-2">
                <Textarea
                  value={draftValue}
                  onChange={(event) =>
                    setDrafts((prev) => ({
                      ...prev,
                      [def.id]: event.target.value,
                    }))
                  }
                  placeholder={t(def.placeholderKey)}
                  className="min-h-[160px] w-full max-w-none"
                  disabled={saving}
                />
                <div className="flex items-center justify-between text-xs text-mid-gray">
                  <span>
                    {t("settings.postProcessing.prompts.counter", {
                      count: draftValue.length,
                      max: MAX_PROMPT_LENGTH,
                    })}
                  </span>
                  <Button
                    type="button"
                    size="sm"
                    onClick={() => handleSave(def.id, def.name)}
                    disabled={!isDirty || saving}
                  >
                    {t("settings.postProcessing.prompts.save")}
                  </Button>
                </div>
                {error && <div className="text-xs text-red-500">{error}</div>}
              </div>
            </SettingContainer>
          </div>
        );
      })}
      <div className="text-xs text-mid-gray">
        {t("settings.postProcessing.prompts.promptTip")}
      </div>
    </div>
  );
};

export const PostProcessingSettingsApi = React.memo(
  PostProcessingSettingsApiComponent,
);
PostProcessingSettingsApi.displayName = "PostProcessingSettingsApi";

export const PostProcessingSettingsPrompts = React.memo(
  PostProcessingSettingsPromptsComponent,
);
PostProcessingSettingsPrompts.displayName = "PostProcessingSettingsPrompts";

export const PostProcessingSettings: React.FC = () => {
  const { t } = useTranslation();

  return (
    <div className="max-w-3xl w-full mx-auto space-y-6">
      <SettingsGroup title={t("settings.postProcessing.api.title")}>
        <PostProcessingSettingsApi />
      </SettingsGroup>

      <SettingsGroup title={t("settings.postProcessing.prompts.title")}>
        <PostProcessingSettingsPrompts />
      </SettingsGroup>
    </div>
  );
};
