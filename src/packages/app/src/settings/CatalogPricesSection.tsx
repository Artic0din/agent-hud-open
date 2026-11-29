import { Fragment, useState, type ReactNode } from "react";
import type {
  CatalogPriceRow,
  CustomPrice,
  PriceRow,
} from "@agent-hud/protocol";
import type { Translate } from "@agent-hud/ui/format";
import { LinkButton } from "./SettingsControls";
import { TextInput } from "./SettingsFields";
import {
  Collapsible,
  Pill,
  Row,
  Section,
  type PillTone,
} from "./SettingsPrimitives";
import { PriceEditor } from "./PriceFields";

/**
 * Every model the price catalog lists, used or not, so the owner can read
 * and override any list price. Folded away by default; a search shows the
 * matching models without their vendor headers.
 */
export function CatalogPricesSection({
  rows,
  customPrices,
  pending,
  t,
  origin,
  money,
  onSave,
}: {
  rows: CatalogPriceRow[];
  customPrices: Record<string, CustomPrice>;
  pending: boolean;
  t: Translate;
  origin: (row: Pick<PriceRow, "price">) => [string, PillTone];
  money: (value: number, currency: string) => string;
  onSave: (next: Record<string, CustomPrice>) => Promise<boolean>;
}) {
  const [query, setQuery] = useState("");
  const [editing, setEditing] = useState<string | null>(null);
  const customCount = rows.filter((row) => row.custom).length;
  const needle = query.trim().toLowerCase();
  const matches = needle
    ? rows.filter((row) =>
        [row.name, row.model, row.vendor].some((text) =>
          text.toLowerCase().includes(needle),
        ),
      )
    : rows;
  const detail = (row: CatalogPriceRow) => {
    const rates = row.price
      ? t("{{input}} in · {{output}} out", {
          input: money(row.price.input, row.price.currency),
          output: money(row.price.output, row.price.currency),
        })
      : null;
    return [row.name !== row.model ? row.model : null, rates]
      .filter(Boolean)
      .join(" · ");
  };
  const modelRow = (row: CatalogPriceRow) => {
    const [label, tone] = origin(row);
    return (
      <Fragment key={row.id}>
        <Row title={row.name} detail={detail(row)}>
          <Pill tone={tone}>{label}</Pill>
          {editing !== row.id && (
            <LinkButton disabled={pending} onClick={() => setEditing(row.id)}>
              {row.custom ? t("Edit price") : t("Set price")}
            </LinkButton>
          )}
        </Row>
        {editing === row.id && (
          <PriceEditor
            row={row}
            custom={row.custom}
            pending={pending}
            t={t}
            onSave={async (price) => {
              const next = { ...customPrices };
              if (price) next[row.model] = price;
              else delete next[row.model];
              if (await onSave(next)) setEditing(null);
            }}
            onCancel={() => setEditing(null)}
          />
        )}
      </Fragment>
    );
  };
  const items: ReactNode[] = [];
  for (let index = 0; index < matches.length; index += 1) {
    const row = matches[index];
    if (!needle && (index === 0 || matches[index - 1].vendor !== row.vendor)) {
      items.push(<Row key={`vendor:${row.vendor}`} muted title={row.vendor} />);
    }
    items.push(modelRow(row));
  }
  return (
    <Section plain>
      <Collapsible
        title={t("Catalog models")}
        defaultOpen={false}
        summary={
          <>
            <span className="settings-row-subtitle">
              {t("{{count}} models", { count: rows.length })}
            </span>
            {customCount > 0 && (
              <Pill tone="blue">
                {t("{{number}} custom", { number: customCount })}
              </Pill>
            )}
          </>
        }
      >
        <div className="settings-row">
          <TextInput
            label={t("Search models")}
            placeholder={t("Search models")}
            value={query}
            change={setQuery}
            width="100%"
          />
        </div>
        {matches.length === 0 && <Row muted title={t("No model matches")} />}
        {items}
      </Collapsible>
    </Section>
  );
}
