import { Fragment, useState } from "react";
import type { CustomPlanPrice, PlanValueAccount } from "@agent-hud/protocol";
import { listPrice, type Language, type Translate } from "@agent-hud/ui/format";
import { AgentLogo } from "./AgentLogo";
import { LinkButton } from "./SettingsControls";
import { FormActions, InlineForm, TextInput } from "./SettingsFields";
import { Pill, Row, Section } from "./SettingsPrimitives";

/** Core enforces these bounds (`plan_value::custom`). */
const MIN_MONTHLY_USD = 0.01;
const MAX_MONTHLY_USD = 100_000;
const MAX_PLAN_NAME = 80;

/**
 * Each signed-in account's monthly price, which Plan value divides its worth
 * by: the tier's list price, or the owner's own (`customPlanPrices`).
 */
export function PlanPricesSection({
  accounts,
  prices,
  pending,
  language,
  t,
  onSave,
}: {
  accounts: PlanValueAccount[];
  prices: Record<string, CustomPlanPrice>;
  pending: boolean;
  language: Language;
  t: Translate;
  onSave: (next: Record<string, CustomPlanPrice>) => Promise<boolean>;
}) {
  const [editing, setEditing] = useState<string | null>(null);
  const save = async (id: string, price: CustomPlanPrice | null) => {
    const next = { ...prices };
    if (price) next[id] = price;
    else delete next[id];
    if (await onSave(next)) setEditing(null);
  };
  return (
    <Section title={t("Plan prices")}>
      {accounts.map((account) => {
        const custom = account.custom ?? null;
        const [label, tone] = custom
          ? [t("Custom"), "blue" as const]
          : account.plan
            ? [t("List price"), "gray" as const]
            : [t("Unpriced"), "orange" as const];
        const price = account.plan
          ? t("{{price}}/mo", {
              price: listPrice(account.plan.monthlyUSD, "USD", language),
            })
          : t("No monthly list price");
        return (
          <Fragment key={account.id}>
            <Row
              icon={<AgentLogo source={account.provider} size={18} />}
              title={
                account.plan?.name ??
                account.planLabel ??
                account.providerName ??
                account.provider
              }
              detail={`${account.name} · ${price}`}
            >
              <Pill tone={tone}>{label}</Pill>
              {editing !== account.id && (
                <LinkButton
                  disabled={pending}
                  onClick={() => setEditing(account.id)}
                >
                  {custom ? t("Edit price") : t("Set price")}
                </LinkButton>
              )}
            </Row>
            {editing === account.id && (
              <PlanPriceEditor
                account={account}
                pending={pending}
                t={t}
                onSave={(next) => void save(account.id, next)}
                onCancel={() => setEditing(null)}
              />
            )}
          </Fragment>
        );
      })}
    </Section>
  );
}

function PlanPriceEditor({
  account,
  pending,
  t,
  onSave,
  onCancel,
}: {
  account: PlanValueAccount;
  pending: boolean;
  t: Translate;
  onSave: (price: CustomPlanPrice | null) => void;
  onCancel: () => void;
}) {
  const custom = account.custom ?? null;
  const [usd, setUsd] = useState(() => {
    const start = custom?.monthlyUSD ?? account.plan?.monthlyUSD;
    return start === undefined ? "" : String(start);
  });
  const [name, setName] = useState(custom?.name ?? "");
  const monthlyUSD = Number(usd);
  const trimmedName = name.trim();
  const nameValid =
    [...trimmedName].length <= MAX_PLAN_NAME && !/\p{Cc}/u.test(trimmedName);
  const valid =
    usd.trim() !== "" &&
    Number.isFinite(monthlyUSD) &&
    monthlyUSD >= MIN_MONTHLY_USD &&
    monthlyUSD <= MAX_MONTHLY_USD &&
    nameValid;
  return (
    <InlineForm
      onSubmit={() => {
        if (!valid || pending) return;
        onSave({ monthlyUSD, name: trimmedName || null });
      }}
    >
      <Row title={t("Monthly price (USD)")}>
        <TextInput
          label={t("Monthly price (USD)")}
          value={usd}
          change={setUsd}
          decimal
          width={96}
          autoFocus
        />
      </Row>
      <Row title={t("Plan name")}>
        <TextInput
          label={t("Plan name")}
          value={name}
          change={setName}
          placeholder={account.plan?.name ?? account.planLabel ?? ""}
        />
      </Row>
      <FormActions
        t={t}
        pending={pending}
        ready={valid}
        submit={t("Save")}
        onCancel={onCancel}
        start={
          custom && (
            <LinkButton disabled={pending} onClick={() => onSave(null)}>
              {t("Use the automatic price")}
            </LinkButton>
          )
        }
      />
    </InlineForm>
  );
}
