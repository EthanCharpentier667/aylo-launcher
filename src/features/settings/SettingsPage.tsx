import { useNavigate } from "react-router";
import { Page } from "@/app/Page";
import { WELCOME_PATH } from "@/app/routes";
import { Button } from "@/components/ui/Button";
import { t } from "@/i18n";

/** A placeholder until its screen is built; it can already show the welcome again. */
export function SettingsPage() {
  const navigate = useNavigate();
  return (
    <Page
      title={t("page.settings.title")}
      description={t("page.settings.soon")}
      actions={
        <Button
          onClick={() => {
            void navigate(WELCOME_PATH);
          }}
        >
          {t("welcome.reopen")}
        </Button>
      }
    />
  );
}
