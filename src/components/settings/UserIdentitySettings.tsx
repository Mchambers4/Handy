import React, { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { Input } from "@/components/ui/Input";
import { SettingContainer } from "@/components/ui";
import { useSettings } from "../../hooks/useSettings";

export const UserIdentitySettings: React.FC = () => {
  const { t } = useTranslation();
  const { getSetting, updateSetting, isUpdating } = useSettings();
  const username = getSetting("username") || "";
  const rank = getSetting("rank") || "";
  const [usernameDraft, setUsernameDraft] = useState("");
  const [rankDraft, setRankDraft] = useState("");

  useEffect(() => {
    setUsernameDraft(username);
  }, [username]);

  useEffect(() => {
    setRankDraft(rank);
  }, [rank]);

  return (
    <div className="space-y-4">
      <SettingContainer
        title={t("settings.general.identity.name.title")}
        description={t("settings.general.identity.name.description")}
        descriptionMode="tooltip"
        layout="horizontal"
        grouped={true}
      >
        <Input
          type="text"
          value={usernameDraft}
          onChange={(event) => setUsernameDraft(event.target.value)}
          onBlur={() => {
            if (usernameDraft !== username) {
              void updateSetting("username", usernameDraft);
            }
          }}
          placeholder={t("settings.general.identity.name.placeholder")}
          disabled={isUpdating("username")}
          variant="compact"
          className="min-w-[320px]"
        />
      </SettingContainer>

      <SettingContainer
        title={t("settings.general.identity.rank.title")}
        description={t("settings.general.identity.rank.description")}
        descriptionMode="tooltip"
        layout="horizontal"
        grouped={true}
      >
        <Input
          type="text"
          value={rankDraft}
          onChange={(event) => setRankDraft(event.target.value)}
          onBlur={() => {
            if (rankDraft !== rank) {
              void updateSetting("rank", rankDraft);
            }
          }}
          placeholder={t("settings.general.identity.rank.placeholder")}
          disabled={isUpdating("rank")}
          variant="compact"
          className="min-w-[320px]"
        />
      </SettingContainer>
    </div>
  );
};
