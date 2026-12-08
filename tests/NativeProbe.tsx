import { Canvas, cleanup, mount, setColorScheme, signal, Text, View } from "nsh";
import { Editor, Switch, Table, TableBody, TableCell, TableRow } from "nsh/base";
import { Window } from "nsh/desktop";
import { FlyEnv } from "flyenv-native";

function Probe() {
  const dark = signal(false), transfer = signal("waiting"), locale = signal("waiting");
  const draft = signal("events {}");
  cleanup(FlyEnv.watchDownload(raw => transfer.set(JSON.parse(raw).state)));
  void FlyEnv.request("settings.get", "{}").then(raw => locale.set(JSON.parse(raw).locale));
  return <View class="flex-1 bg-background">
    <Switch testID="probe-switch" checked={dark()} onChange={({checked}) => {
      dark.set(checked); setColorScheme(checked ? "dark" : "light");
    }} trackClass="h-5 w-10 bg-primary rounded-full" thumbClass="size-4 bg-card rounded-full"/>
    <Table><TableBody><TableRow><TableCell><Text>{locale()} · {transfer()}</Text></TableCell></TableRow></TableBody></Table>
    <Canvas style={{width:48,height:48}} draw={cx => {cx.fillStyle = dark() ? "#ffffff" : "#000000"; cx.fillRect(4,4,40,40);}}/>
    <Text>{dark() ? "Dark" : "Light"}</Text>
    <Editor testID="probe-editor" class="flex-1" value={draft()} language="nginx" onChange={({value})=>draft.set(value)} />
    <Text>{draft()}</Text>
  </View>;
}
mount(() => <Window id="probe">{Probe}</Window>);
