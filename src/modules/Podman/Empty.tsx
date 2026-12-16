import { colorScheme, Image, Text, View } from "nsh"
import emptyLight from "../../../assets/icons/mkcert-empty-light.svg"
import emptyDark from "../../../assets/icons/mkcert-empty-dark.svg"

export function Empty(p: { text: string; small?: boolean }) {
  return <View class="items-center py-10 gap-5">
    <Image src={colorScheme() === "dark" ? emptyDark : emptyLight} class={p.small ? "w-7 h-[30px]" : "w-40 h-[174px]"} />
    <Text class="text-sm text-muted-foreground">{p.text}</Text>
  </View>
}
