import { appInfo, Image, Scroll, Text, View } from "nsh"
import { ExternalLink, font, panel } from "../../components/UI/index"
import { images } from "../../components/UI/icons"
import { t } from "../../lang/index"
import "./lang"

export default function About() {
  const { version } = appInfo()
  return (
    <View class={panel}>
      <View class="flex-row items-baseline gap-3 border-b border-border px-3 py-4">
        <Text class="text-2xl text-foreground">FlyEnv</Text>
        <Text class={font}>{version ? `Version ${version}` : t("setup.aboutVersionUnavailable")}</Text>
      </View>
      <Scroll class="flex-1 min-h-0">
        <View class="gap-6 px-10 pb-5 pt-8">
          <View class="gap-6">
            <Image src={images.logo} class="size-32 self-center" />
            <View class="items-start">
              <ExternalLink id="about-home" label="FlyEnv - https://flyenv.com" href="https://flyenv.com" />
            </View>
          </View>
          <View class="gap-3">
            <Text class={font + " leading-6"}>{t("setup.aboutThanks")}</Text>
            <Text class={font + " leading-6"}>{t("setup.aboutSupport")}</Text>
            <View class="flex-row flex-wrap items-center gap-2">
              <Text class={font}>GitHub</Text>
              <ExternalLink id="about-repository" label="https://github.com/xpf0000/FlyEnv"
                href="https://github.com/xpf0000/FlyEnv" />
            </View>
            <View class="flex-row flex-wrap items-center gap-2">
              <Text class={font}>{t("setup.aboutSponsor")}</Text>
              <ExternalLink id="about-support" label="https://flyenv.com/license.html" href="https://flyenv.com/license.html" />
            </View>
          </View>
        </View>
      </Scroll>
    </View>
  )
}
