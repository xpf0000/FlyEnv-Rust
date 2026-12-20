import { Image, signal, View, type ViewRef } from "nsh"
import { Button, Dialog } from "nsh/base"
import { locale } from "../../lang"
import close from "../../../assets/icons/element-plus/Close.svg"
import smaller from "../../../assets/icons/element-plus/ZoomOut.svg"
import larger from "../../../assets/icons/element-plus/ZoomIn.svg"
import fit from "../../../assets/icons/element-plus/ScaleToOriginal.svg"
import actual from "../../../assets/icons/element-plus/FullScreen.svg"
import left from "../../../assets/icons/element-plus/RefreshLeft.svg"
import right from "../../../assets/icons/element-plus/RefreshRight.svg"

const title = (zh: string, en: string) => (locale() === "zh-CN" ? zh : en)

/** Mount for one image. Width and height are the source dimensions in logical pixels. */
export function ImageViewer(p: { src: string; width: number; height: number; onClose(): void }) {
  let canvas: ViewRef | undefined
  const viewport = signal({ width: 0, height: 0 })
  const full = signal(false)
  const scale = signal(1)
  const angle = signal(0)
  const pan = signal({ x: 0, y: 0 })
  let origin = { x: 0, y: 0 }
  const zoom = (factor: number) => scale.set(Math.max(0.2, Math.min(7, scale() * factor)))
  const toggle = () => {
    full.set(!full())
    scale.set(1)
    angle.set(0)
    pan.set({ x: 0, y: 0 })
  }
  const ratio = () => scale() * (full() ? 1 : Math.min(1, viewport().width / p.width, viewport().height / p.height))
  const tool = "size-11 items-center justify-center rounded-full hover:bg-white/10"
  return (
    <Dialog
      open
      onOpen={() => canvas?.focus()}
      closeOnEscape
      closeOnBackdropPress={false}
      class="h-full w-full"
      backdropClass="bg-black/50"
      onOpenChange={({ open }) => {
        if (!open) p.onClose()
      }}
    >
      <View
        testID="viewer"
        focusable
        ref={(value) => {
          canvas = value
        }}
        class="flex-1 items-center justify-center overflow-hidden"
        onLayout={({ bounds }) => viewport.set(bounds.size)}
        onWheel={({ delta }) => {
          if (delta.y) zoom(delta.y < 0 ? 1.2 : 1 / 1.2)
        }}
        onKeyDown={({ key }) => {
          if (key === "ArrowUp") zoom(1.2)
          if (key === "ArrowDown") zoom(1 / 1.2)
          if (key === " ") toggle()
        }}
      >
        <View
          testID="viewer-image"
          class="shrink-0"
          style={{
            width: p.width * ratio(),
            height: p.height * ratio(),
            transform: [{ translateX: pan().x }, { translateY: pan().y }, { rotate: angle() + "deg" }],
          }}
          onStartShouldSetResponder={() => true}
          onResponderGrant={(e) => {
            origin = { x: e.pageX - pan().x, y: e.pageY - pan().y }
          }}
          onResponderMove={(e) => pan.set({ x: e.pageX - origin.x, y: e.pageY - origin.y })}
        >
          <Image src={p.src} class="h-full w-full object-contain" />
        </View>
        <Button
          class="absolute right-10 top-10 size-11 items-center justify-center rounded-full bg-[#193153]/80 hover:bg-[#193153]"
          testID="viewer-close"
          accessibilityLabel={title("关闭", "Close")}
          onPress={p.onClose}
        >
          <Image src={close} class="size-6 tint-white" />
        </Button>
        <View class="absolute bottom-[30px] h-11 w-[280px] flex-row items-center justify-center rounded-full bg-[#193153]/80">
          <Button class={tool} testID="viewer-out" accessibilityLabel={title("缩小", "Zoom out")} onPress={() => zoom(1 / 1.2)}>
            <Image src={smaller} class="size-[22px] tint-white" />
          </Button>
          <Button class={tool} testID="viewer-in" accessibilityLabel={title("放大", "Zoom in")} onPress={() => zoom(1.2)}>
            <Image src={larger} class="size-[22px] tint-white" />
          </Button>
          <Button
            class={tool + " mx-3"}
            testID="viewer-fit"
            accessibilityLabel={full() ? title("适应窗口", "Fit window") : title("原始尺寸", "Original size")}
            onPress={toggle}
          >
            <Image src={full() ? fit : actual} class="size-[22px] tint-white" />
          </Button>
          <Button
            class={tool}
            testID="viewer-left"
            accessibilityLabel={title("向左旋转", "Rotate left")}
            onPress={() => angle.set(angle() - 90)}
          >
            <Image src={left} class="size-[22px] tint-white" />
          </Button>
          <Button
            class={tool}
            testID="viewer-right"
            accessibilityLabel={title("向右旋转", "Rotate right")}
            onPress={() => angle.set(angle() + 90)}
          >
            <Image src={right} class="size-[22px] tint-white" />
          </Button>
        </View>
      </View>
    </Dialog>
  )
}
