import { settingsActions } from "@/lib/settings-actions";
import { CollapsibleCard } from "./CollapsibleCard";
import { cn } from "@/lib/utils";
import { useSettingsStore } from "@/stores/settings-store";

// ORIENTATION card — Figma 2310:2740 (light) / 487:11331 (dark). Two tiles
// (Horizontal/Vertical) each showing a miniature glass overlay preview centered
// in a sunken area; the selected tile gets a 2px brand inside stroke. All sizes
// are px/tokens, not rem: the app's 14px root would shrink rem utilities.

function MetricLabel({
  children,
  className,
}: {
  children: React.ReactNode;
  className?: string;
}) {
  return (
    <span
      className={cn(
        "text-[10px] font-medium uppercase leading-[12px] tracking-[1px] text-white/70",
        className,
      )}
    >
      {children}
    </span>
  );
}

// A preview value: 16px number on Figma's 19px text box, optional 12px unit.
// The unit is leading-none so it never grows the 19px line box.
function Value({
  children,
  unit,
  unitWeight = "font-medium",
}: {
  children: React.ReactNode;
  unit?: string;
  unitWeight?: string;
}) {
  return (
    <span className="text-[16px] font-normal leading-[19px] text-white">
      <span className="tracking-[-0.32px]">{children}</span>
      {unit && (
        <span className={cn("text-[12px] leading-none tracking-[-0.24px]", unitWeight)}>
          {unit}
        </span>
      )}
    </span>
  );
}

const FpsValue = () => <Value>120</Value>;
const TempValue = () => <Value unit="°C">46</Value>;
const PercentValue = () => (
  <Value unit="%" unitWeight="font-semibold">
    12
  </Value>
);

// Glass shell shared by both previews (Figma 487:11343 / 487:11360). Figma
// strokes the 1px edge inside its 4px padding, so CSS padding is 3px + border.
// The 64% black sits in background-image so dark mode can put Figma's solid
// #47546f plate (487:11342 / 487:11359, no token) underneath as the same
// element's background-color: one edge, no plate halo. Figma's plate frame
// clips the glass shadow, so dark mode drops it.
function Glass({
  className,
  children,
}: {
  className: string;
  children: React.ReactNode;
}) {
  return (
    <div
      className={cn(
        "flex gap-[var(--spacingXxxs)] border border-white/[0.05] p-[3px] backdrop-blur-[12px]",
        "shadow-[0px_4px_24px_0px_rgba(0,0,0,0.25)] dark:bg-[#47546f] dark:shadow-none", // fe-gate-ignore: Figma 487:11342 plate, no token
        className,
      )}
      style={{ backgroundImage: "linear-gradient(rgba(0,0,0,0.64), rgba(0,0,0,0.64))" /* fe-gate-ignore: Figma glass fill, no token */ }}
    >
      {children}
    </div>
  );
}

// One metric chip: pill in the horizontal preview, 8px-rounded row in the
// vertical one (Figma 487:11345 / 487:11362).
function Chip({
  vertical,
  children,
}: {
  vertical?: boolean;
  children: React.ReactNode;
}) {
  return (
    <span
      className={cn(
        "flex items-center gap-[var(--spacingS)] px-[var(--spacingS)]",
        vertical
          ? "w-full rounded-[var(--cornerL)] py-[var(--spacingXs)]"
          : "rounded-full py-[var(--spacingXxxs)]",
      )}
      style={{ backgroundColor: "rgba(0,0,0,0.24)" /* fe-gate-ignore: Figma chip fill, no token */ }}
    >
      {children}
    </span>
  );
}

function HorizontalPreview() {
  return (
    <Glass className="items-center rounded-full">
      <Chip>
        <MetricLabel>FPS</MetricLabel>
        <FpsValue />
      </Chip>
      <Chip>
        <MetricLabel>CPU</MetricLabel>
        <TempValue />
        <PercentValue />
      </Chip>
    </Glass>
  );
}

function VerticalPreview() {
  return (
    <Glass className="flex-col rounded-[var(--cornerXl)]">
      <Chip vertical>
        <MetricLabel className="w-[28px]">FPS</MetricLabel>
        <FpsValue />
      </Chip>
      <Chip vertical>
        <MetricLabel className="w-[28px]">CPU</MetricLabel>
        <TempValue />
        <PercentValue />
      </Chip>
    </Glass>
  );
}

function OrientationTile({
  selected,
  onClick,
  label,
  children,
}: {
  selected: boolean;
  onClick: () => void;
  label: string;
  children: React.ReactNode;
}) {
  return (
    <button
      type="button"
      onClick={onClick}
      className={cn(
        "relative flex h-full min-w-0 flex-1 flex-col overflow-hidden rounded-[var(--cornerL)] bg-[var(--bgSurfaceRaised)] text-left shadow-[0px_4px_8px_0px_rgba(0,0,0,0.02)]",
        "focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-1",
      )}
    >
      <div className="flex min-h-0 flex-1 px-[var(--spacingXxxs)] pt-[var(--spacingXxxs)]">
        <div className="flex h-full w-full items-center justify-center overflow-hidden rounded-[var(--cornerS)] bg-[var(--bgSurfaceSunkenSubtle)]">
          {children}
        </div>
      </div>
      <div className="flex w-full items-center p-[var(--spacingM)]">
        <span className="text-[14px] font-medium leading-[normal] text-[var(--textHeading)]">
          {label}
        </span>
      </div>
      {/* Figma inside stroke: an overlay border, so switching 1px/2px never
          shifts the content and the stroke paints above the sunken area. */}
      <span
        aria-hidden
        className={cn(
          "pointer-events-none absolute inset-0 rounded-[var(--cornerL)]",
          selected
            ? "border-2 border-[var(--borderBrand)]"
            : "border border-[var(--borderBold)]",
        )}
      />
    </button>
  );
}

export function OrientationPicker() {
  const settings = useSettingsStore((s) => s.settings);
  const updateSettings = settingsActions.updateSettings;

  return (
    <CollapsibleCard title="Orientation">
      <div className="flex h-[187px] gap-[var(--spacingM)]">
        <OrientationTile
          selected={settings.isHorizontal}
          onClick={() => updateSettings({ isHorizontal: true })}
          label="Horizontal"
        >
          <HorizontalPreview />
        </OrientationTile>
        <OrientationTile
          selected={!settings.isHorizontal}
          onClick={() => updateSettings({ isHorizontal: false })}
          label="Vertical"
        >
          <VerticalPreview />
        </OrientationTile>
      </div>
    </CollapsibleCard>
  );
}
