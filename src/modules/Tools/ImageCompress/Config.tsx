import { t } from "../../../lang"
import close from "../../../../assets/icons/element-plus/Close.svg"
import plus from "../../../../assets/icons/element-plus/Plus.svg"
import minus from "../../../../assets/icons/element-plus/Minus.svg"
import picture from "../../../../assets/icons/element-plus/Picture.svg"
import arrow from "../../../../assets/icons/element-plus/ArrowRight.svg"
import { Image, Text, View } from "nsh"
import { Button, Checkbox, NumberInput, Radio, RadioGroup, Input, Select, Slider } from "nsh/base"
import { Check, Toggle, ColorPicker } from "../../../components/UI"
import type { Controller } from "./Controller"
import { tr } from "./Labels"

const labelClass = "text-sm text-foreground"

export function Heading(p: { title: string }) {
  return <Text class="text-lg font-medium text-foreground">{p.title}</Text>
}

function Group(p: { divider?: boolean; title: string; children?: import("nsh").JSX.Element }) {
  return (
    <View class={p.divider ? "gap-3 border-t border-border pt-4" : "gap-3 rounded-lg border border-border p-4"}>
      <Text class="text-sm font-medium text-foreground">{p.title}</Text>
      {p.children}
    </View>
  )
}

const spin = "w-8 h-[15px] bg-muted border-input items-center justify-center disabled:opacity-40 hover:bg-accent"
const side = "h-[30px] w-8 items-center justify-center bg-muted border-input disabled:opacity-40 hover:bg-accent"
const limits: Record<string, number[]> = {
  width: [1, 9999],
  height: [1, 9999],
  "border.width": [1, 9999],
  "roundedCorners.radius": [1, 9999],
  "png.compressionLevel": [0, 9],
  "avif.effort": [1, 9],
  rotate: [0, 359],
  blur: [0, 100, 0.1],
  "sharpen.sigma": [0, 10, 0.1],
  gamma: [1, 3, 0.1],
  "modulate.hue": [-180, 180],
  "modulate.brightness": [0, 3, 0.1],
  "modulate.saturation": [0, 3, 0.1],
  "threshold.value": [0, 255],
  "watermark.content.fontSize": [12, 300],
  "watermark.position.offsetX": [0, 200],
  "watermark.position.offsetY": [0, 200],
  "watermark.spacing": [10, 9999, 10],
  "texture.lineWidth": [1, 20],
  "texture.dotSize": [1, 20],
  "texture.size": [5, 100, 5],
  "texture.angle": [0, 359],
  "texture.scale": [0.1, 5, 0.1],
}

function Editor(p: { state: Controller; name: string; label: string; numeric?: boolean; placeholder?: string }) {
  const current = () => String(p.state.get(p.name) ?? "")
  const range = () =>
    p.name.endsWith("opacity") || p.name === "texture.intensity"
      ? [0, 1, 0.05]
      : p.name === "texture.size" && p.state.get("texture.type") === "dot"
        ? [10, 100, 5]
        : (limits[p.name] ?? [0, 100])
  const step = () => range()[2] ?? 1
  const simple = () => ["width", "height", "border.width", "roundedCorners.radius", "watermark.spacing"].includes(p.name)
  const disabled = () =>
    p.state.loading() ||
    (p.name.endsWith("offsetX") && p.state.get("watermark.position.horizontal") === "center") ||
    (p.name.endsWith("offsetY") && p.state.get("watermark.position.vertical") === "middle")
  const set = (n: number) => {
    if (Number.isFinite(n))
      p.state.edit(p.name, Math.min(range()[1], Math.max(range()[0], Number((Math.round(n / step()) * step()).toFixed(2)))))
  }
  return (
    <View class="min-w-28 flex-1 gap-2">
      <Text class={labelClass}>{p.label}</Text>
      <If
        when={p.numeric}
        else={
          <If
            when={p.name.toLowerCase().endsWith("color")}
            else={<EditableField state={p.state} name={p.name} label={p.label} placeholder={p.placeholder} />}
          >
            <ColorPicker
              testID={"image-compress-field-" + p.name}
              label={p.label}
              value={current()}
              alpha={p.name !== "border.color"}
              disabled={disabled()}
              onChange={(value) => p.state.edit(p.name, value)}
              onClear={() => p.state.edit(p.name, p.name === "border.color" ? "#BDBDBD" : null)}
            />
          </If>
        }
      >
        <View class="flex-row items-center gap-[30px]">
          <If when={!simple()}>
            <Slider
              class="min-w-8 flex-1"
              accessibilityLabel={p.label}
              min={range()[0]}
              max={range()[1]}
              step={step()}
              disabled={disabled()}
              value={Number(current())}
              onChange={({ value }) => {
                if (typeof value === "number") set(value)
              }}
              trackClass="h-8 justify-center"
              indicatorClass="h-1.5 rounded-full bg-[#e8eff7] dark:bg-input"
              rangeClass={disabled() ? "bg-disabled" : "bg-primary"}
              thumbClass={"size-5 rounded-full border-2 bg-card " + (disabled() ? "border-disabled" : "border-primary")}
            />
          </If>
          <NumberInput
            testID={"image-compress-field-" + p.name}
            accessibilityLabel={p.label}
            controlsRight={simple()}
            min={range()[0]}
            max={range()[1]}
            step={step()}
            value={current() ? Number(current()) : null}
            disabled={disabled()}
            placeholder={p.placeholder}
            onChange={({ value }) => {
              if (value !== null) set(value)
              else if (simple()) p.state.edit(p.name, null)
            }}
            class={
              (simple() ? "flex-1" : "w-[130px]") +
              " h-8 flex-row items-center overflow-hidden rounded border border-input bg-card focus-within:border-primary disabled:bg-muted"
            }
            inputClass="h-[30px] min-w-0 flex-1 text-center text-sm text-foreground disabled:text-disabled"
            controlsClass={simple() ? "border-l border-input" : ""}
            incrementButtonClass={simple() ? spin + " border-b" : side + " border-l"}
            decrementButtonClass={simple() ? spin : side + " border-r"}
            incrementButton={
              !simple() ? (
                <Image src={plus} class="size-3.5 tint-foreground" />
              ) : (
                <Image src={arrow} class="size-3 -rotate-90 tint-foreground" />
              )
            }
            decrementButton={
              !simple() ? (
                <Image src={minus} class="size-3.5 tint-foreground" />
              ) : (
                <Image src={arrow} class="size-3 rotate-90 tint-foreground" />
              )
            }
          />
        </View>
      </If>
    </View>
  )
}

type Choice = [string, string]

function Radios(p: { state: Controller; name: string; label: string; choices: Choice[] }) {
  return (
    <View class="gap-2">
      <Text class={labelClass}>{p.label}</Text>
      <RadioGroup axis="horizontal" class="flex-row gap-[30px]" accessibilityLabel={p.label}>
        <Each of={p.choices} key={(choice) => choice[0]}>
          {(choice) => (
            <Radio
              class="h-8 flex-row items-center gap-2"
              checked={p.state.get(p.name) === choice()[0]}
              onChange={() => p.state.edit(p.name, choice()[0])}
            >
              <View
                class={
                  "size-3.5 rounded-full " +
                  (p.state.get(p.name) === choice()[0] ? "border-[5px] border-primary" : "border border-input")
                }
              />
              <Text class={p.state.get(p.name) === choice()[0] ? "text-sm text-primary" : labelClass}>{choice()[1]}</Text>
            </Radio>
          )}
        </Each>
      </RadioGroup>
    </View>
  )
}

function ChoiceField(p: { state: Controller; name: string; label: string; choices: Choice[] }) {
  return (
    <View class="min-w-28 flex-1 gap-2">
      <Text class={labelClass}>{p.label}</Text>
      <Select
        testID={"image-compress-field-" + p.name}
        accessibilityLabel={p.label}
        disabled={p.state.loading()}
        value={String(p.state.get(p.name) ?? "")}
        items={p.choices.map(([value, title]) => ({ value, title }))}
        onChange={({ value }) => {
          if (typeof value !== "string") return
          p.state.edit(p.name, value)
          if (p.name === "texture.type") {
            if (value === "custom") p.state.edit("texture.customImage", "")
            else {
              p.state.edit("texture.color", "rgba(255,255,255,0.4)")
              if (value !== "noise") p.state.edit("texture.size", value === "line" ? 30 : 20)
              if (value === "grid" || value === "line") p.state.edit("texture.lineWidth", 1)
              if (value === "dot") p.state.edit("texture.dotSize", 2)
              if (value === "noise") p.state.edit("texture.intensity", 0.05)
            }
          }
        }}
        cover={false}
        offset={4}
        trigger={
          <View class="h-8 w-full flex-row items-center rounded border border-input bg-card px-3 hover:border-primary">
            <Text class="flex-1 text-sm text-foreground">
              {p.choices.find((c) => c[0] === p.state.get(p.name))?.[1] ?? String(p.state.get(p.name) ?? "")}
            </Text>
            <Image src={arrow} class="size-3 rotate-90 tint-disabled" />
          </View>
        }
        popupClass="rounded border border-input bg-dialog py-1"
        itemClass="min-h-8 justify-center px-3 text-sm text-dialog-foreground focus:bg-dropdown-focus selected:text-primary"
      />
    </View>
  )
}

function Flag(p: { state: Controller; name: string; label: string }) {
  const checked = () => p.state.get(p.name) === true
  return (
    <Checkbox
      testID={"image-compress-field-" + p.name}
      checked={checked()}
      disabled={p.state.loading()}
      accessibilityLabel={p.label}
      onChange={(e) => p.state.edit(p.name, !!e.checked)}
      class="h-8 flex-row items-center gap-2 disabled:opacity-50"
      indicatorClass="size-3.5 items-center justify-center rounded-sm border border-input checked:border-primary checked:bg-primary"
      indicator={<Text class="text-xs text-primary-foreground">{checked() ? "✓" : ""}</Text>}
    >
      <Text class={checked() ? "text-sm text-primary" : labelClass}>{p.label}</Text>
    </Checkbox>
  )
}

function Enabled(p: { state: Controller; name: string; label: string }) {
  return (
    <View class="flex-1 gap-2">
      <Text class={labelClass}>{p.label}</Text>
      <View class="h-8 items-start justify-center">
        <Toggle
          id={"image-compress-field-" + p.name}
          label={p.label}
          checked={p.state.get(p.name) === true}
          preference
          disabled={p.state.loading()}
          onChange={() => p.state.edit(p.name, p.state.get(p.name) !== true)}
        />
      </View>
    </View>
  )
}

function EditableField(p: { state: Controller; name: string; label: string; placeholder?: string; asset?: boolean }) {
  const value = () => String(p.state.get(p.name) ?? "")
  return (
    <View
      class={
        "h-8 flex-row items-center overflow-hidden rounded border border-input bg-card focus-within:border-primary " +
        (p.asset ? "min-w-0 flex-1 rounded-r-none border-r-0" : "")
      }
    >
      <Input
        class="h-[30px] min-w-0 flex-1 px-2 text-sm text-foreground"
        accessibilityLabel={p.label}
        testID={"image-compress-field-" + p.name}
        value={value()}
        disabled={p.state.loading()}
        placeholder={p.placeholder}
        onChange={({ value }) => p.state.edit(p.name, value)}
      />
      <If when={!!value() && (p.asset || p.name === "watermark.content.text")}>
        <Button
          testID={"image-compress-clear-" + p.name}
          accessibilityLabel={t("clear")}
          class="size-7 items-center justify-center rounded-full hover:bg-muted"
          onPress={() => p.state.edit(p.name, "")}
        >
          <Image src={close} class="size-3.5 tint-muted-foreground" />
        </Button>
      </If>
    </View>
  )
}

function Asset(p: { state: Controller; name: string; label: string }) {
  return (
    <View class="gap-2">
      <Text class={labelClass}>{p.label}</Text>
      <View class="flex-row items-center">
        <EditableField state={p.state} name={p.name} label={p.label} asset placeholder={tr("preview.selectImageFile")} />
        <Button
          class="h-8 w-[46px] items-center justify-center rounded-r border border-input bg-muted"
          testID={"image-compress-asset-" + p.name}
          accessibilityLabel={tr("preview.selectImageFile")}
          disabled={p.state.picking()}
          onPress={() => void p.state.pickOverlay(p.name)}
        >
          <Image src={picture} class="size-4 tint-muted-foreground" />
        </Button>
      </View>
    </View>
  )
}

const formats = ["jpeg", "png", "webp", "avif", "gif", "tiff", "heif"]
export const codecs = formats.slice(0, 4)
const choices = (keys: string[], prefix = ""): Choice[] => keys.map((key) => [key, tr(prefix + key)])

export function Basic(p: { state: Controller }) {
  return (
    <>
      <Heading title={tr("basicConfig.title")} />
      <View class="flex-row flex-wrap gap-4">
        <Editor state={p.state} name="width" label={tr("basicConfig.widthPixels")} numeric placeholder={tr("basicConfig.auto")} />
        <Editor state={p.state} name="height" label={tr("basicConfig.heightPixels")} numeric placeholder={tr("basicConfig.auto")} />
      </View>
      <View class="mt-2 flex-row gap-4">
        <ChoiceField
          state={p.state}
          name="format"
          label={tr("basicConfig.outputFormat")}
          choices={[["none", tr("basicConfig.keepOriginalFormat")], ...choices(formats, "formats.")]}
        />
        <Enabled state={p.state} name="compressOpen" label={tr("basicConfig.enableCompression")} />
      </View>
      <View class="mt-2">
        <Group divider title={tr("basicConfig.advancedOptions")}>
          <View class="mt-4 flex-row flex-wrap gap-x-[30px]">
            <Flag state={p.state} name="withoutEnlargement" label={tr("basicConfig.preventEnlargement")} />
            <Flag state={p.state} name="fastShrinkOnLoad" label={tr("basicConfig.fastShrinkLoading")} />
            <Flag state={p.state} name="withMetadata" label={tr("basicConfig.preserveMetadata")} />
          </View>
        </Group>
      </View>
    </>
  )
}

export function Compression(p: { state: Controller; format: string }) {
  const label = (key: string) => tr("compressConfig." + key)
  return (
    <>
      <Editor state={p.state} name={p.format + ".quality"} label={label("quality")} numeric />
      <View class="gap-4">
        <If when={p.format === "jpeg"}>
          <Flag state={p.state} name="jpeg.progressive" label={label("progressiveLoading")} />
          <Flag state={p.state} name="jpeg.mozjpeg" label={label("mozjpegOptimization")} />
          <Radios
            state={p.state}
            name="jpeg.chromaSubsampling"
            label={label("colorSampling")}
            choices={["4:4:4", "4:2:0"].map((value) => [value, value])}
          />
        </If>
        <If when={p.format === "png"}>
          <Editor state={p.state} name="png.compressionLevel" label={label("compressionLevel")} numeric />
          <Flag state={p.state} name="png.adaptiveFiltering" label={label("adaptiveFiltering")} />
          <Flag state={p.state} name="png.palette" label={label("palette")} />
        </If>
        <If when={p.format === "webp"}>
          <Editor state={p.state} name="webp.alphaQuality" label={label("alphaQuality")} numeric />
          <Flag state={p.state} name="webp.lossless" label={label("lossless")} />
          <Flag state={p.state} name="webp.smartSubsample" label={label("smartSubsampling")} />
        </If>
        <If when={p.format === "avif"}>
          <Editor state={p.state} name="avif.effort" label={label("encodingStrength")} numeric />
          <Flag state={p.state} name="avif.lossless" label={label("lossless")} />
        </If>
      </View>
    </>
  )
}

export function CommonCompression(p: { state: Controller }) {
  const label = (key: string) => tr("compressConfig." + key)
  return (
    <Group divider title={label("commonOptions")}>
      <View class="gap-3">
        <Flag state={p.state} name="withoutReduction" label={label("preventReduction")} />
        <Check
          checked={!!p.state.get("withIccProfile")}
          label={label("preserveIccProfile")}
          onChange={(value) => p.state.edit("withIccProfile", value ? "srgb" : "")}
        />
        <ChoiceField
          state={p.state}
          name="kernel"
          label={label("kernelAlgorithm")}
          choices={choices(["nearest", "linear", "cubic", "lanczos2", "lanczos3"], "compressConfig.")}
        />
      </View>
    </Group>
  )
}

export function Effects(p: { state: Controller }) {
  const label = (key: string) => tr("effectsConfig." + key)
  return (
    <>
      <Heading title={label("title")} />
      <Group title={label("edges")}>
        <Flag state={p.state} name="border.enabled" label={label("border")} />
        <If when={p.state.get("border.enabled") === true}>
          <View class="flex-row flex-wrap gap-4">
            <Editor state={p.state} name="border.width" label={label("borderWidth")} numeric />
            <Editor state={p.state} name="border.color" label={label("borderColor")} />
          </View>
        </If>
        <Flag state={p.state} name="roundedCorners.enabled" label={label("roundedCorners")} />
        <If when={p.state.get("roundedCorners.enabled") === true}>
          <Editor state={p.state} name="roundedCorners.radius" label={label("cornerRadius")} numeric />
        </If>
      </Group>
      <Group title={label("rotateFlip")}>
        <View class="flex-row flex-wrap gap-4">
          <Enabled state={p.state} name="flip" label={label("verticalFlip")} />
          <Enabled state={p.state} name="flop" label={label("horizontalFlip")} />
        </View>
        <View>
          <Editor state={p.state} name="rotate" label={label("rotationAngle")} numeric />
        </View>
      </Group>
      <Group title={label("blurSharpen")}>
        <View class="gap-4 xl:flex-row">
          <Editor state={p.state} name="blur" label={label("blurStrength")} numeric />
          <Editor state={p.state} name="sharpen.sigma" label={label("sharpenStrength")} numeric />
        </View>
      </Group>
      <Group title={label("colorAdjustment")}>
        <View class="gap-4 xl:flex-row">
          <Editor state={p.state} name="gamma" label={label("gamma")} numeric />
          <Editor state={p.state} name="modulate.hue" label={label("hue")} numeric />
        </View>
        <View class="gap-4 xl:flex-row">
          <Editor state={p.state} name="modulate.brightness" label={label("brightness")} numeric />
          <Editor state={p.state} name="modulate.saturation" label={label("saturation")} numeric />
        </View>
        <View class="gap-4 xl:flex-row">
          <Editor state={p.state} name="opacity" label={label("opacity")} numeric />
        </View>
        <Flag state={p.state} name="threshold.enabled" label={label("threshold")} />
        <If when={p.state.get("threshold.enabled") === true}>
          <Editor state={p.state} name="threshold.value" label={label("threshold")} numeric />
        </If>
      </Group>
      <Group title={label("effects")}>
        <View class="flex-row flex-wrap gap-4">
          <Flag state={p.state} name="grayscale" label={label("grayscale")} />
          <Flag state={p.state} name="negate" label={label("invert")} />
          <Flag state={p.state} name="normalise" label={label("normalize")} />
        </View>
        <ChoiceField
          state={p.state}
          name="toColorspace"
          label={label("colorSpace")}
          choices={[...choices(["srgb", "rgb", "cmyk", "lab"], "colorSpaces."), ["b-w", tr("colorSpaces.bw")]]}
        />
      </Group>
      <Group title={label("whiteEdgeRemoval")}>
        <Flag state={p.state} name="trim" label={label("enableWhiteEdgeRemoval")} />
      </Group>
    </>
  )
}

function PositionMark(p: { x: string; y: string; selected: boolean }) {
  const bar = () => (p.selected ? "bg-[#60a5fa]" : "bg-[#94a3b8]")
  return (
    <View class="flex-1">
      <If when={p.y !== "middle"}>
        <View class={"absolute h-[5px] w-full rounded-sm " + (p.y === "top" ? "top-0 " : "bottom-0 ") + bar()} />
      </If>
      <If when={p.x !== "center"}>
        <View class={"absolute w-[5px] h-full rounded-sm " + (p.x === "left" ? "left-0 " : "right-0 ") + bar()} />
      </If>
      <If when={p.x === "center" && p.y === "middle"}>
        <View class={"flex-1 rounded-[5px] border-[5px] " + (p.selected ? "border-[#60a5fa]" : "border-[#94a3b8]")} />
      </If>
    </View>
  )
}

export function Watermark(p: { state: Controller }) {
  const label = (key: string) => tr("watermarkConfig." + key)
  return (
    <>
      <Heading title={label("title")} />
      <Flag state={p.state} name="watermark.enabled" label={label("enableWatermark")} />
      <If when={p.state.get("watermark.enabled") === true}>
        <Radios
          state={p.state}
          name="watermark.type"
          label={label("watermarkType")}
          choices={[
            ["text", label("textWatermark")],
            ["image", label("imageWatermark")],
          ]}
        />
        <If
          when={p.state.get("watermark.type") === "image"}
          else={
            <View class="gap-4">
              <Editor state={p.state} name="watermark.content.text" label={label("watermarkText")} />
              <View class="gap-4 xl:flex-row">
                <Editor state={p.state} name="watermark.content.fontSize" label={tr("textSize")} numeric />
                <Editor state={p.state} name="watermark.content.color" label={label("fontColor")} />
              </View>
              <View class="gap-4 xl:flex-row">
                <Editor state={p.state} name="watermark.content.opacity" label={tr("effectsConfig.opacity")} numeric />
                <View class="flex-1 gap-2">
                  <Text class={labelClass}>{label("backgroundColor")}</Text>
                  <View class="flex-row items-center gap-2">
                    <ColorPicker
                      testID="image-compress-field-watermark.content.backgroundColor"
                      label={label("backgroundColor")}
                      alpha
                      value={String(p.state.get("watermark.content.backgroundColor"))}
                      disabled={p.state.get("watermark.content.backgroundColor") === "transparent"}
                      onChange={(v) => p.state.edit("watermark.content.backgroundColor", v)}
                      onClear={() => p.state.edit("watermark.content.backgroundColor", "transparent")}
                    />
                    <Check
                      checked={p.state.get("watermark.content.backgroundColor") !== "transparent"}
                      label={label("enableBackground")}
                      onChange={(value) => p.state.edit("watermark.content.backgroundColor", value ? "#00000080" : "transparent")}
                    />
                  </View>
                </View>
              </View>
            </View>
          }
        >
          <View class="gap-4">
            <Asset state={p.state} name="watermark.imageOptions.imagePath" label={label("watermarkImagePath")} />
            <View class="flex-row flex-wrap gap-4">
              <Editor state={p.state} name="watermark.imageOptions.width" label={label("width")} placeholder="25%" />
              <Editor state={p.state} name="watermark.imageOptions.height" label={label("height")} placeholder="25%" />
            </View>
            <Editor state={p.state} name="watermark.imageOptions.opacity" label={tr("effectsConfig.opacity")} numeric />
          </View>
        </If>
        <Group divider title={label("positionSettings")}>
          <View class="items-center">
            <View class="gap-2">
              <Each of={["top", "middle", "bottom"]} key={(v) => v}>
                {(v) => (
                  <View class="flex-row gap-2">
                    <Each of={["left", "center", "right"]} key={(h) => h}>
                      {(h) => (
                        <Button
                          class={
                            "size-[37px] rounded-[5px] hover:bg-accent " +
                            (p.state.get("watermark.position.horizontal") === h() && p.state.get("watermark.position.vertical") === v()
                              ? "bg-[#bfdbfe] dark:bg-primary"
                              : "bg-[#e2e8f0] dark:bg-muted")
                          }
                          accessibilityLabel={tr(v()) + " " + tr(h())}
                          onPress={() => {
                            p.state.edit("watermark.position.horizontal", h())
                            p.state.edit("watermark.position.vertical", v())
                          }}
                        >
                          <PositionMark
                            x={h()}
                            y={v()}
                            selected={
                              p.state.get("watermark.position.horizontal") === h() &&
                              p.state.get("watermark.position.vertical") === v()
                            }
                          />
                        </Button>
                      )}
                    </Each>
                  </View>
                )}
              </Each>
            </View>
          </View>
          <View class="gap-4 xl:flex-row">
            <Editor state={p.state} name="watermark.position.offsetX" label={label("horizontalOffset")} numeric />
            <Editor state={p.state} name="watermark.position.offsetY" label={label("verticalOffset")} numeric />
          </View>
          <ChoiceField
            state={p.state}
            name="watermark.repeat"
            label={label("repeatMode")}
            choices={[
              ["single", label("single")],
              ["tile", tr("tile")],
            ]}
          />
          <If when={p.state.get("watermark.repeat") === "tile"}>
            <Editor state={p.state} name="watermark.spacing" label={tr("spacing")} numeric />
          </If>
        </Group>
      </If>
    </>
  )
}

export function Texture(p: { state: Controller }) {
  const label = (key: string) => tr("textureConfig." + key)
  return (
    <>
      <Heading title={label("title")} />
      <Flag state={p.state} name="texture.enabled" label={label("enableTexture")} />
      <If when={p.state.get("texture.enabled") === true}>
        <ChoiceField
          state={p.state}
          name="texture.type"
          label={label("textureType")}
          choices={[["grid", tr("grid")], ...choices(["dot", "line", "noise"], "textureConfig."), ["custom", label("customImage")]]}
        />
        <If when={p.state.get("texture.type") === "custom"}>
          <Asset state={p.state} name="texture.customImage" label={label("customTextureImage")} />
        </If>
        <Group title={label("textureParameters")}>
          <View class="gap-4">
            <Editor state={p.state} name="texture.color" label={label("textureColor")} />
            <Editor state={p.state} name="texture.opacity" label={tr("effectsConfig.opacity")} numeric />
            <If when={["grid", "line"].includes(String(p.state.get("texture.type")))}>
              <Editor state={p.state} name="texture.lineWidth" label={label("lineWidth")} numeric />
              <Editor state={p.state} name="texture.size" label={tr("spacing")} numeric />
            </If>
            <If when={p.state.get("texture.type") === "dot"}>
              <Editor state={p.state} name="texture.dotSize" label={label("dotSize")} numeric />
              <Editor state={p.state} name="texture.size" label={label("dotSpacing")} numeric />
            </If>
            <If when={p.state.get("texture.type") === "noise"}>
              <Editor state={p.state} name="texture.intensity" label={label("noiseIntensity")} numeric />
            </If>
          </View>
        </Group>
        <Group title={label("blendTransform")}>
          <View class="gap-4">
            <ChoiceField
              state={p.state}
              name="texture.blendMode"
              label={label("blendMode")}
              choices={[
                ["over", tr("over")],
                ...choices(["overlay", "multiply", "screen"], "textureConfig."),
                ["soft-light", label("softLight")],
                ["hard-light", label("hardLight")],
              ]}
            />
            <Editor state={p.state} name="texture.angle" label={label("rotationAngleDeg")} numeric />
            <Editor state={p.state} name="texture.scale" label={label("scale")} numeric />
          </View>
        </Group>
      </If>
    </>
  )
}
