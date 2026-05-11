import React, { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { Input } from "@/components/ui/Input";
import { SettingContainer } from "@/components/ui";
import { useSettings } from "../../hooks/useSettings";

interface UserIdentitySettingsProps {
  tooltipInTabOrder?: boolean;
}

export const UserIdentitySettings: React.FC<UserIdentitySettingsProps> = ({
  tooltipInTabOrder = true,
}) => {
  const { t } = useTranslation();
  const { getSetting, updateSetting, isUpdating } = useSettings();
  const username = getSetting("username") || "";
  const rank = getSetting("rank") || "";
  const agency = getSetting("agency") || "";
  const jurisdiction = getSetting("jurisdiction") || "";
  const [usernameDraft, setUsernameDraft] = useState("");
  const [rankDraft, setRankDraft] = useState("");
  const [agencyDraft, setAgencyDraft] = useState("");
  const [jurisdictionDraft, setJurisdictionDraft] = useState("");

  useEffect(() => {
    setUsernameDraft(username);
  }, [username]);

  useEffect(() => {
    setRankDraft(rank);
  }, [rank]);

  useEffect(() => {
    setAgencyDraft(agency);
  }, [agency]);

  useEffect(() => {
    setJurisdictionDraft(jurisdiction);
  }, [jurisdiction]);

  return (
    <>
      <SettingContainer
        title={t("settings.general.identity.name.title")}
        description={t("settings.general.identity.name.description")}
        descriptionMode="tooltip"
        layout="horizontal"
        grouped={true}
        tooltipInTabOrder={tooltipInTabOrder}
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
        tooltipInTabOrder={tooltipInTabOrder}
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

      <SettingContainer
        title={t("settings.general.identity.agency.title")}
        description={t("settings.general.identity.agency.description")}
        descriptionMode="tooltip"
        layout="horizontal"
        grouped={true}
        tooltipInTabOrder={tooltipInTabOrder}
      >
        <Input
          type="text"
          value={agencyDraft}
          onChange={(event) => setAgencyDraft(event.target.value)}
          onBlur={() => {
            if (agencyDraft !== agency) {
              void updateSetting("agency", agencyDraft);
            }
          }}
          placeholder={t("settings.general.identity.agency.placeholder")}
          disabled={isUpdating("agency")}
          variant="compact"
          className="min-w-[320px]"
        />
      </SettingContainer>

      <SettingContainer
        title={t("settings.general.identity.jurisdiction.title")}
        description={t("settings.general.identity.jurisdiction.description")}
        descriptionMode="tooltip"
        layout="horizontal"
        grouped={true}
        tooltipInTabOrder={tooltipInTabOrder}
      >
        <Input
          type="text"
          value={jurisdictionDraft}
          onChange={(event) => setJurisdictionDraft(event.target.value)}
          onBlur={() => {
            if (jurisdictionDraft !== jurisdiction) {
              void updateSetting("jurisdiction", jurisdictionDraft);
            }
          }}
          placeholder={t("settings.general.identity.jurisdiction.placeholder")}
          disabled={isUpdating("jurisdiction")}
          variant="compact"
          className="min-w-[320px]"
        />
      </SettingContainer>
    </>
  );
};
