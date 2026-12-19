import { Text, View } from "nsh"
import { Input, Select } from "nsh/base"
import { Check, Toggle, Action } from "../../../components/UI"
import type { Controller } from "./Controller"
import { tr } from "./Labels"

const field = "h-8 min-w-0 rounded border border-input bg-background px-2 text-sm text-foreground"
const labelClass = "text-sm text-foreground"

export function Heading(p: { title: string }) {
  return <Text class="text-lg font-medium text-foreground">{p.title}</Text>
}

function Group(p: { title: string; children?: import("nsh").JSX.Element }) {
  return <View class="gap-4 rounded border border-border bg-card p-4">
    <Text class="text-base font-medium text-foreground">{p.title}</Text>
    {p.children}
  </View>
}

function Editor(p: { state: Controller; name: string; label: string; numeric?: boolean; placeholder?: string }) {
  const current = () => String(p.state.get(p.name) ?? "")
  return <View class="min-w-28 flex-1 gap-2">
    <Text class={labelClass}>{p.label}</Text>
    <Input class={field} testID={"image-compress-field-" + p.name} value={current()}
      disabled={p.state.loading()} accessibilityLabel={p.label} placeholder={p.placeholder}
      onChange={({ value }) => {
        if (!p.numeric) p.state.edit(p.name, value)
        else if (!value.trim() || Number.isFinite(Number(value))) p.state.edit(p.name, value.trim() ? Number(value) : null)
      }} />
  </View>
}

type Choice = [string, string]

function ChoiceField(p: { state: Controller; name: string; label: string; choices: Choice[] }) {
  return <View class="min-w-28 flex-1 gap-2">
    <Text class={labelClass}>{p.label}</Text>
    <Select testID={"image-compress-field-" + p.name} accessibilityLabel={p.label}
      disabled={p.state.loading()} value={String(p.state.get(p.name) ?? "")}
      items={p.choices.map(([value, title]) => ({ value, title }))}
      onChange={({ value }) => { if (typeof value === "string") p.state.edit(p.name, value) }}
      class="h-8 flex-row items-center justify-between rounded border border-input bg-background px-2 text-sm text-foreground"
      popupClass="rounded border border-input bg-dialog py-1"
      itemClass="min-h-8 justify-center px-3 text-sm text-dialog-foreground focus:bg-dropdown-focus selected:text-primary" />
  </View>
}

function Flag(p: { state: Controller; name: string; label: string }) {
  return <Check checked={p.state.get(p.name) === true} label={p.label} disabled={p.state.loading()}
    onChange={value => p.state.edit(p.name, value)} />
}

function Enabled(p: { state: Controller; name: string; label: string }) {
  return <View class="flex-row items-center gap-3">
    <Toggle id={"image-compress-field-" + p.name} label={p.label} checked={p.state.get(p.name) === true} preference
      disabled={p.state.loading()} onChange={() => p.state.edit(p.name, p.state.get(p.name) !== true)} />
    <Text class={labelClass}>{p.label}</Text>
  </View>
}

function Asset(p: { state: Controller; name: string; label: string }) {
  return <View class="gap-2">
    <Text class={labelClass}>{p.label}</Text>
    <View class="flex-row items-center gap-2">
      <Input class={field + " flex-1"} value={String(p.state.get(p.name) ?? "")} readonly placeholder={tr("preview.selectImageFile")} />
      <Action id={"image-compress-asset-" + p.name} label={tr("preview.selectImageFile")}
        disabled={p.state.picking()} onPress={() => void p.state.pickOverlay(p.name)} />
    </View>
  </View>
}

const formats = ["jpeg", "png", "webp", "avif", "gif", "tiff", "heif"]
export const codecs = formats.slice(0, 4)
const choices = (keys: string[], prefix = ""): Choice[] => keys.map(key => [key, tr(prefix + key)])

export function Basic(p: { state: Controller }) {
  return <>
    <Heading title={tr("basicConfig.title")} />
    <View class="flex-row flex-wrap gap-4">
      <Editor state={p.state} name="width" label={tr("basicConfig.widthPixels")} numeric placeholder={tr("basicConfig.auto")} />
      <Editor state={p.state} name="height" label={tr("basicConfig.heightPixels")} numeric placeholder={tr("basicConfig.auto")} />
    </View>
    <ChoiceField state={p.state} name="format" label={tr("basicConfig.outputFormat")}
      choices={[["none", tr("basicConfig.keepOriginalFormat")], ...choices(formats, "formats.")]} />
    <Enabled state={p.state} name="compressOpen" label={tr("basicConfig.enableCompression")} />
    <Group title={tr("basicConfig.advancedOptions")}>
      <View class="flex-row flex-wrap gap-4">
        <Flag state={p.state} name="withoutEnlargement" label={tr("basicConfig.preventEnlargement")} />
        <Flag state={p.state} name="fastShrinkOnLoad" label={tr("basicConfig.fastShrinkLoading")} />
        <Flag state={p.state} name="withMetadata" label={tr("basicConfig.preserveMetadata")} />
      </View>
    </Group>
  </>
}

export function Compression(p: { state: Controller; format: string }) {
  const label = (key: string) => tr("compressConfig." + key)
  return <>
    <Editor state={p.state} name={p.format + ".quality"} label={label("quality")} numeric />
    <View class="flex-row flex-wrap gap-4">
      <If when={p.format === "jpeg"}>
        <Flag state={p.state} name="jpeg.progressive" label={label("progressiveLoading")} />
        <Flag state={p.state} name="jpeg.mozjpeg" label={label("mozjpegOptimization")} />
        <ChoiceField state={p.state} name="jpeg.chromaSubsampling" label={label("colorSampling")}
          choices={["4:2:0", "4:4:4", "4:2:2"].map(value => [value, value])} />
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
}

export function CommonCompression(p: { state: Controller }) {
  const label = (key: string) => tr("compressConfig." + key)
  return <Group title={label("commonOptions")}>
    <View class="flex-row flex-wrap items-center gap-4">
      <Flag state={p.state} name="withoutReduction" label={label("preventReduction")} />
      <Check checked={!!p.state.get("withIccProfile")} label={label("preserveIccProfile")}
        onChange={value => p.state.edit("withIccProfile", value ? "srgb" : "")} />
      <ChoiceField state={p.state} name="kernel" label={label("kernelAlgorithm")}
        choices={choices(["nearest", "linear", "cubic", "lanczos2", "lanczos3"], "compressConfig.")} />
    </View>
  </Group>
}

export function Effects(p: { state: Controller }) {
  const label = (key: string) => tr("effectsConfig." + key)
  return <>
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
        <Flag state={p.state} name="flip" label={label("verticalFlip")} />
        <Flag state={p.state} name="flop" label={label("horizontalFlip")} />
        <Editor state={p.state} name="rotate" label={label("rotationAngle")} numeric />
      </View>
    </Group>
    <Group title={label("blurSharpen")}>
      <View class="flex-row flex-wrap gap-4">
        <Editor state={p.state} name="blur" label={label("blurStrength")} numeric />
        <Editor state={p.state} name="sharpen.sigma" label={label("sharpenStrength")} numeric />
      </View>
    </Group>
    <Group title={label("colorAdjustment")}>
      <View class="flex-row flex-wrap gap-4">
        <Editor state={p.state} name="gamma" label={label("gamma")} numeric />
        <Editor state={p.state} name="modulate.hue" label={label("hue")} numeric />
        <Editor state={p.state} name="modulate.brightness" label={label("brightness")} numeric />
        <Editor state={p.state} name="modulate.saturation" label={label("saturation")} numeric />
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
      <ChoiceField state={p.state} name="toColorspace" label={label("colorSpace")}
        choices={[...choices(["srgb", "rgb", "cmyk", "lab"], "colorSpaces."), ["b-w", tr("colorSpaces.bw")]]} />
    </Group>
    <Group title={label("whiteEdgeRemoval")}>
      <Flag state={p.state} name="trim" label={label("enableWhiteEdgeRemoval")} />
    </Group>
  </>
}

export function Watermark(p: { state: Controller }) {
  const label = (key: string) => tr("watermarkConfig." + key)
  return <>
    <Heading title={label("title")} />
    <Enabled state={p.state} name="watermark.enabled" label={label("enableWatermark")} />
    <If when={p.state.get("watermark.enabled") === true}>
      <ChoiceField state={p.state} name="watermark.type" label={label("watermarkType")}
        choices={[["text", label("textWatermark")], ["image", label("imageWatermark")]]} />
      <If when={p.state.get("watermark.type") === "image"} else={
        <Group title={label("textWatermark")}>
          <Editor state={p.state} name="watermark.content.text" label={label("watermarkText")} />
          <View class="flex-row flex-wrap gap-4">
            <Editor state={p.state} name="watermark.content.fontSize" label={tr("textSize")} numeric />
            <Editor state={p.state} name="watermark.content.color" label={label("fontColor")} />
            <Editor state={p.state} name="watermark.content.opacity" label={tr("effectsConfig.opacity")} numeric />
          </View>
          <Check checked={p.state.get("watermark.content.backgroundColor") !== "transparent"}
            label={label("enableBackground")} onChange={value => p.state.edit("watermark.content.backgroundColor", value ? "#FFFFFF" : "transparent")} />
          <If when={p.state.get("watermark.content.backgroundColor") !== "transparent"}>
            <Editor state={p.state} name="watermark.content.backgroundColor" label={label("backgroundColor")} />
          </If>
        </Group>
      }>
        <Group title={label("imageWatermark")}>
          <Asset state={p.state} name="watermark.imageOptions.imagePath" label={label("watermarkImagePath")} />
          <View class="flex-row flex-wrap gap-4">
            <Editor state={p.state} name="watermark.imageOptions.width" label={label("width")} placeholder="25%" />
            <Editor state={p.state} name="watermark.imageOptions.height" label={label("height")} placeholder="25%" />
            <Editor state={p.state} name="watermark.imageOptions.opacity" label={tr("effectsConfig.opacity")} numeric />
          </View>
        </Group>
      </If>
      <Group title={label("positionSettings")}>
        <View class="flex-row flex-wrap gap-4">
          <ChoiceField state={p.state} name="watermark.position.horizontal" label={tr("horizontal")} choices={choices(["left", "center", "right"])} />
          <ChoiceField state={p.state} name="watermark.position.vertical" label={tr("vertical")} choices={choices(["top", "middle", "bottom"])} />
          <Editor state={p.state} name="watermark.position.offsetX" label={label("horizontalOffset")} numeric />
          <Editor state={p.state} name="watermark.position.offsetY" label={label("verticalOffset")} numeric />
        </View>
        <ChoiceField state={p.state} name="watermark.repeat" label={label("repeatMode")}
          choices={[["single", label("single")], ["tile", tr("tile")]]} />
        <If when={p.state.get("watermark.repeat") === "tile"}>
          <Editor state={p.state} name="watermark.spacing" label={tr("spacing")} numeric />
        </If>
      </Group>
    </If>
  </>
}

export function Texture(p: { state: Controller }) {
  const label = (key: string) => tr("textureConfig." + key)
  return <>
    <Heading title={label("title")} />
    <Enabled state={p.state} name="texture.enabled" label={label("enableTexture")} />
    <If when={p.state.get("texture.enabled") === true}>
      <ChoiceField state={p.state} name="texture.type" label={label("textureType")}
        choices={[["grid", tr("grid")], ...choices(["dot", "line", "noise"], "textureConfig."), ["custom", label("customImage")]]} />
      <If when={p.state.get("texture.type") === "custom"}>
        <Asset state={p.state} name="texture.customImage" label={label("customTextureImage")} />
      </If>
      <Group title={label("textureParameters")}>
        <View class="flex-row flex-wrap gap-4">
          <If when={p.state.get("texture.type") !== "custom"}>
            <Editor state={p.state} name="texture.color" label={label("textureColor")} />
          </If>
          <Editor state={p.state} name="texture.opacity" label={tr("effectsConfig.opacity")} numeric />
          <If when={["grid", "line"].includes(String(p.state.get("texture.type")))}>
            <Editor state={p.state} name="texture.lineWidth" label={label("lineWidth")} numeric />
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
        <View class="flex-row flex-wrap gap-4">
          <ChoiceField state={p.state} name="texture.blendMode" label={label("blendMode")}
            choices={[["over", tr("over")], ...choices(["overlay", "multiply", "screen"], "textureConfig."),
              ["soft-light", label("softLight")], ["hard-light", label("hardLight")]]} />
          <Editor state={p.state} name="texture.angle" label={label("rotationAngleDeg")} numeric />
          <Editor state={p.state} name="texture.scale" label={label("scale")} numeric />
        </View>
      </Group>
    </If>
  </>
}
