import { View, Text, signal } from "nsh"
import { Button } from "nsh/base"
export default function page(call: (n: number) => Promise<number>) {
  const label = signal("Start one")
  let input = 6
  async function go() {
    try {
      const value = await call(input++)
      label.set("First " + (value + 1))
    } catch (e) {
      label.set(String(e))
    }
  }
  return (
    <View>
      <Button
        testID="counter"
        accessibilityLabel={label()}
        onPress={() => void go()}
      >
        <Text>{label()}</Text>
      </Button>
    </View>
  )
}
