"""Exercise Timestamp Conversion through the registered macOS Tools page."""
import argparse
from datetime import datetime
import json
from pathlib import Path
import tempfile
from zoneinfo import ZoneInfo

from native_window import live_window, root
from node_window import application_environment

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--screenshots-dir", type=Path)
parser.add_argument("--width", type=int, choices=[800, 1200], default=1200)
parser.add_argument("--timezone", choices=["UTC", "America/New_York"], default="UTC")
parser.add_argument("--zh-dark", action="store_true", help="check the original minimum-width Chinese dark state")
args = parser.parse_args()


def shot(name):
    if args.screenshots_dir is None:
        return ""
    filename = args.screenshots_dir / f"timestamp-{args.width}-{name}.png"
    filename.parent.mkdir(parents=True, exist_ok=True)
    return f"await app.screenshot({json.dumps(str(filename.resolve()))})\n"


def enter_date(value):
    return (f'await app.type("id:timestamp-date-input",{json.dumps(value)})\n'
            'await app.keyboard.press("enter")\n')


def edit_calendar(id_part, value):
    target = json.dumps(f"id:timestamp-calendar-{id_part}")
    return (f'await app.clear({target})\n'
            f'await app.type({target},{json.dumps(value)})\n'
            f'await app.submit({target})\n')


def local_seconds(*parts):
    return int(datetime(*parts, tzinfo=ZoneInfo(args.timezone)).timestamp())


def reopen_timestamp():
    return ('await app.press("id:tools-home")\n'
            'await app.waitFor("id:tools-open-Timestamp")\n'
            'await app.press("id:tools-open-Timestamp")\n'
            'await app.waitFor("id:timestamp-to-date-input")\n')


with tempfile.TemporaryDirectory(prefix="flyenv-timestamp-appkit-") as temporary:
    base = Path(temporary).resolve()
    home = base / "data"
    home.mkdir()
    entries = json.loads((root / "docs/v1/INVENTORY.json").read_text())["entries"]
    visible = {item["id"].split(".", 1)[1]: False for item in entries if item["id"].startswith("module.")}
    visible["tools"] = True
    (home / "module-visibility.json").write_text(json.dumps({"showItem": visible, "onboardingVersion": 1}))
    if args.zh_dark:
        (home / "settings.json").write_text(json.dumps({"locale": "zh-CN", "theme": "dark", "accent": "#409eff"}))
    env = application_environment(base, base / "fnm", base / "nvm")
    env.update(TZ=args.timezone, LANG="en_US.UTF-8")
    epoch = datetime.fromtimestamp(0, ZoneInfo(args.timezone))
    negative = (epoch.replace(second=59, minute=59, hour=23, day=31, month=12, year=1969)
                if args.timezone == "UTC" else epoch.replace(second=59, minute=59, hour=18))
    local_date = negative.strftime("%Y-%m-%d %H:%M:%S")
    height = 600 if args.zh_dark else 800
    with live_window("App.tsx", home, env=env, startup_timeout=900) as steps:
        steps(f'await app.setViewport({args.width},{height})\n'
              f'expect(app.window("main").state()?.contentBounds.size).toEqual({{width:{args.width},height:{height}}})\n'
              'await app.waitFor("id:nav-tools")\nawait app.press("id:nav-tools")\n'
              'await app.waitFor("id:tools-open-Timestamp")\n'
              'await app.press("id:tools-open-Timestamp")\n'
              'await app.waitFor("id:timestamp-current")\n'
              'const readCurrent = () => Number(app.accessibility("id:timestamp-current")?.label?.match(/\\d+/)?.[0]);\n'
              'const initial = readCurrent();\n'
              'expect(Math.abs(initial - Math.round(Date.now() / 1000)) <= 3).toBe(true)\n'
              'await app.waitUntil(() => readCurrent() > initial)\n')
        if args.zh_dark:
            steps('expect(app.shows("id:tools-aside-Timestamp")).toBe(false)\n'
                  'await app.press("id:timestamp-calendar")\n'
                  'await app.waitFor("label:选择日期")\n'
                  'expect(app.texts().filter(value=>["日","一","二","三","四","五","六"].includes(value)))'
                  '.toEqual(["日","一","二","三","四","五","六"])\n'
                  + shot("calendar-zh-dark")
                  + 'await app.press("id:timestamp-calendar-confirm")\n'
                  'await app.waitUntil(() => !app.shows("id:timestamp-calendar-time"))\n')
            print(f"Timestamp Conversion Chinese dark popup passed at {args.width} points.")
            raise SystemExit(0)
        steps('expect(app.value("id:timestamp-to-date-result")).toBe("")\n'
              'expect(app.value("id:timestamp-to-unix-result")).toBe("")\n' + shot("empty"))
        steps('await app.type("id:timestamp-to-date-input", "0x10seconds")\n'
              'expect(app.value("id:timestamp-to-date-result")).toMatch(/:16\\b/)\n')
        steps('await app.press("id:timestamp-to-date-unit")\n')
        steps('await app.press("role:option[Millisecond]")\n')
        steps('expect(app.value("id:timestamp-to-date-result")).toMatch(/:00\\b/)\n')
        steps(reopen_timestamp()
              + 'await app.type("id:timestamp-to-date-input","8640000000000001")\n'
              + 'await app.waitUntil(() => app.value("id:timestamp-to-date-result")==="Invalid Date")\n')
        steps(reopen_timestamp()
              + 'await app.type("id:timestamp-to-date-input","not a date")\n'
              + 'expect(app.value("id:timestamp-to-date-result")).toBe("")\n')
        date_inputs = [
            ("2024/11/03 01:30:00", "2024-11-03 01:30:00"),
            ("2024-11-03T01:30:00Z", "2024-11-03 01:30:00"),
            ("November 3, 2024 01:30:00", "2024-11-03 01:30:00"),
            ("2024", "2024-01-01 00:00:00"),
            ("2024-00-00 00:00:00", "2024-01-01 00:00:00"),
            ("2024-03-10 03:30:56", "2024-03-10 03:30:56"),
            ("1880-01-01 12:34:56", "1880-01-01 12:34:56"),
        ]
        for date_text, expected in date_inputs:
            expected_unix = int(datetime.strptime(expected, "%Y-%m-%d %H:%M:%S")
                                .replace(tzinfo=ZoneInfo(args.timezone)).timestamp())
            script = reopen_timestamp() + enter_date(date_text)
            if date_text == "2024":
                script += ('await app.keyboard.press("arrowdown")\n'
                           + shot("calendar") + 'await app.keyboard.press("escape")\n')
            script += (f'expect(app.value("id:timestamp-date-input")).toBe({json.dumps(expected)})\n'
                       f'expect(app.value("id:timestamp-to-unix-result")).toBe({json.dumps(str(expected_unix))})\n')
            steps(script)
        historical = local_seconds(1880, 1, 1, 12, 34, 56)
        steps(reopen_timestamp()
              + f'await app.type("id:timestamp-to-date-input", "{historical}")\n'
              + 'expect(app.value("id:timestamp-to-date-result")).toMatch(/12:34:56/)\n')
        comparable_date = "2024-11-03 01:30:00"
        expected_pick = local_seconds(2024, 11, 4, 1, 30)
        expected_edit = local_seconds(2024, 11, 5, 12, 34, 56)
        steps(reopen_timestamp()
              + 'await app.type("id:timestamp-to-date-input","0x10")\n'
              + enter_date(comparable_date)
              + 'await app.press("id:timestamp-calendar")\n'
              + 'await app.waitFor("id:timestamp-calendar-time")\n'
              + shot("calendar-comparable")
              + 'expect(app.shows("label:2024-12-07")).toBe(true)\n'
              + 'await app.press("label:2024-11-04")\n'
              + f'expect(app.value("id:timestamp-to-unix-result")).toBe("{expected_pick}")\n'
              + 'await app.waitFor("id:timestamp-calendar-date")\n'
              + edit_calendar("date", "2024-11-05junk")
              + edit_calendar("time", "12-34-56")
              + f'expect(app.value("id:timestamp-to-unix-result")).toBe("{expected_edit}")\n'
              + 'await app.press("id:timestamp-calendar-confirm")\n'
              + 'await app.waitUntil(() => !app.shows("id:timestamp-calendar-time"))\n'
              + f'expect(app.value("id:timestamp-to-unix-result")).toBe("{expected_edit}")\n'
              + 'await app.press("id:timestamp-calendar")\n'
              + 'await app.waitFor("id:timestamp-calendar-now")\n'
              + 'await app.press("id:timestamp-calendar-now")\n'
              + 'await app.waitUntil(() => !app.shows("id:timestamp-calendar-time"))\n'
              + 'expect(Math.abs(Number(app.value("id:timestamp-to-unix-result")) - Date.now() / 1000) < 4).toBe(true)\n'
              + 'await app.press("id:timestamp-calendar")\n'
              + 'await app.keyboard.press("escape")\n')
        steps(reopen_timestamp() + enter_date(comparable_date)
              + 'await app.press("id:timestamp-calendar")\n'
              + 'await app.press("id:timestamp-calendar-next-month")\n'
              + 'expect(app.value("id:timestamp-date-input")).toBe("2024-11-03 01:30:00")\n'
              + 'expect(app.shows("text:December")).toBe(true)\n'
              + 'await app.press("id:timestamp-calendar-next-year")\n'
              + 'expect(app.shows("text:2025")).toBe(true)\n'
              + 'await app.press("id:timestamp-calendar-confirm")\n'
              + 'expect(app.value("id:timestamp-date-input")).toBe("2024-11-03 01:30:00")\n'
              + 'await app.press("id:timestamp-calendar")\n'
              + 'await app.press("id:timestamp-calendar-next-month")\n'
              + edit_calendar("time", "24:00:00")
              + f'expect(app.value("id:timestamp-to-unix-result")).toBe("{local_seconds(2024, 12, 3)}")\n'
              + 'await app.press("id:timestamp-calendar-year")\n'
              + 'expect(app.shows("text:2020 - 2029")).toBe(true)\n'
              + 'expect(app.shows("id:timestamp-calendar-confirm")).toBe(false)\n'
              + 'await app.press("id:timestamp-calendar-next-year")\n'
              + 'expect(app.shows("text:2030 - 2039")).toBe(true)\n'
              + 'expect(app.value("id:timestamp-date-input")).toBe("2024-12-03 00:00:00")\n'
              + 'await app.press("label:2031")\n'
              + 'expect(app.value("id:timestamp-date-input")).toBe("2031-12-03 00:00:00")\n'
              + 'await app.press("label:Sep")\n'
              + 'expect(app.value("id:timestamp-date-input")).toBe("2031-09-01 00:00:00")\n'
              + 'await app.keyboard.press("escape")\n'
              + 'await app.waitUntil(() => !app.shows("id:timestamp-calendar-time"))\n'
              + 'expect(app.value("id:timestamp-date-input")).toBe("2031-09-01 00:00:00")\n')
        steps(reopen_timestamp() + enter_date("2024-09-03 12:00:56")
              + 'await app.press("id:timestamp-calendar")\n'
              + 'expect(app.shows("label:2024-08-25")).toBe(true)\n'
              + 'expect(app.shows("label:2024-10-05")).toBe(true)\n'
              + 'await app.press("label:2024-08-31")\n'
              + 'expect(app.value("id:timestamp-date-input")).toBe("2024-08-31 12:00:56")\n'
              + 'await app.keyboard.press("escape")\n'
              + 'await app.waitUntil(() => !app.shows("id:timestamp-calendar-time"))\n'
              + 'await app.compose("id:timestamp-date-input", "")\n'
              + 'await app.keyboard.press("arrowdown")\n'
              + 'await app.waitFor("id:timestamp-calendar-time")\n'
              + 'await app.keyboard.press("arrowright")\n'
              + 'expect(app.value("id:timestamp-date-input")).toBe("2024-09-01 12:00:56")\n'
              + 'await app.keyboard.press("enter")\n'
              + 'await app.waitUntil(() => !app.shows("id:timestamp-calendar-time"))\n')
        steps(reopen_timestamp()
              + 'await app.press("id:timestamp-calendar")\n'
              + 'await app.press("id:timestamp-calendar-confirm")\n'
              + 'await app.waitUntil(() => !app.shows("id:timestamp-calendar-time"))\n'
              + 'expect(Math.abs(Number(app.value("id:timestamp-to-unix-result")) - Date.now() / 1000) < 4).toBe(true)\n')
        steps(reopen_timestamp() + enter_date("2024-11-05 12:34:56")
              + 'await app.press("id:timestamp-calendar")\n'
              + 'await app.compose("id:timestamp-calendar-time", "")\n'
              + 'await app.waitFor("id:timestamp-clock-cancel")\n'
              + shot("clock-comparable")
              + 'await app.press("id:timestamp-clock-minutes-35")\n'
              + 'expect(app.value("id:timestamp-date-input")).toBe("2024-11-05 12:35:56")\n'
              + 'await app.press("id:timestamp-clock-cancel")\n'
              + 'expect(app.value("id:timestamp-date-input")).toBe("2024-11-05 12:34:56")\n'
              + 'expect(app.shows("id:timestamp-calendar-confirm")).toBe(true)\n'
              + 'await app.compose("id:timestamp-calendar-date", "")\n'
              + 'await app.compose("id:timestamp-calendar-time", "")\n'
              + 'await app.waitFor("id:timestamp-clock-confirm")\n'
              + 'await app.press("id:timestamp-clock-hours-13")\n'
              + 'await app.press("id:timestamp-clock-confirm")\n'
              + 'expect(app.value("id:timestamp-date-input")).toBe("2024-11-05 13:34:56")\n'
              + 'expect(app.shows("id:timestamp-calendar-confirm")).toBe(true)\n'
              + 'await app.press("id:timestamp-calendar-confirm")\n')
        steps(reopen_timestamp() + enter_date("2024-11-05 12:34:56")
              + 'await app.press("id:timestamp-calendar")\n'
              + 'await app.compose("id:timestamp-calendar-time", "")\n'
              + 'await app.waitFor("id:timestamp-clock-minutes")\n'
              + 'await app.scroll("id:timestamp-clock-minutes", 32)\n'
              + 'const scrolled = app.value("id:timestamp-date-input")\n'
              + 'expect(scrolled).toMatch(/^2024-11-05 12:\\d{2}:56$/)\n'
              + 'expect(Number(scrolled.slice(14,16))).toBeGreaterThan(34)\n'
              + 'await app.keyboard.press("escape")\n'
              + 'await app.waitUntil(() => !app.shows("id:timestamp-calendar-time"))\n'
              + 'expect(app.shows("id:timestamp-clock-minutes")).toBe(false)\n'
              + 'expect(app.value("id:timestamp-date-input")).toBe(scrolled)\n')
        steps(reopen_timestamp()
              + 'await app.press("id:timestamp-calendar")\n'
              + 'await app.compose("id:timestamp-calendar-time", "")\n'
              + 'await app.waitFor("id:timestamp-clock-minutes")\n'
              + 'const minute = app.accessibility("id:timestamp-current")?.label?.match(/\\d+/)?.[0]\n'
              + 'await app.scroll("id:timestamp-clock-minutes", Number(minute) % 3600 >= 3300 ? -32 : 32)\n'
              + 'await app.waitUntil(() => app.value("id:timestamp-date-input") !== "")\n'
              + 'await app.press("id:timestamp-clock-cancel")\n'
              + 'expect(app.shows("id:timestamp-calendar-confirm")).toBe(true)\n'
              + 'expect(app.value("id:timestamp-date-input")).toBe("")\n'
              + 'expect(app.value("id:timestamp-to-unix-result")).toBe("")\n'
              + 'await app.keyboard.press("escape")\n')
        if args.timezone == "America/New_York":
            for clock_button, expected in [("minutes-31", "03:31:56"), ("confirm", "03:30:56")]:
                steps(reopen_timestamp() + enter_date("2024-02-10 02:30:56")
                      + 'await app.press("id:timestamp-calendar")\n'
                      + 'await app.press("id:timestamp-calendar-next-month")\n'
                      + 'expect(app.value("id:timestamp-date-input")).toBe("2024-02-10 02:30:56")\n'
                      + 'await app.compose("id:timestamp-calendar-time", "")\n'
                      + f'await app.press("id:timestamp-clock-{clock_button}")\n'
                      + f'expect(app.value("id:timestamp-date-input")).toBe("2024-02-10 {expected}")\n'
                      + 'await app.keyboard.press("escape")\n'
                      + 'await app.waitUntil(() => !app.shows("id:timestamp-calendar-time"))\n')
        steps(reopen_timestamp()
              + enter_date(local_date)
              + 'await app.waitUntil(() => app.value("id:timestamp-to-unix-result")==="-1")\n'
              + 'await app.press("id:timestamp-from-date-unit")\nawait app.press("role:option[Millisecond]")\n'
              + 'await app.waitUntil(() => app.value("id:timestamp-to-unix-result")==="-1000")\n'
              + shot("converted")
              + 'await app.press("id:timestamp-calendar")\n'
              + shot("calendar")
              + 'await app.keyboard.press("escape")\n'
              + 'await app.press("id:tools-favorite")\n'
              + 'await app.waitFor("text:Remove from Favorites")\n')
        steps(reopen_timestamp()
              + enter_date(local_date)
              + 'await app.waitFor("id:timestamp-clear-date")\n'
              + 'await app.press("id:timestamp-clear-date")\n'
              + 'expect(app.value("id:timestamp-to-unix-result")).toBe("")\n'
              + 'expect(app.value("id:timestamp-date-input")).toBe("")\n')
        steps(reopen_timestamp()
              + enter_date("not a date")
              + 'expect(app.value("id:timestamp-date-input")).toBe("not a date")\n'
              + 'await app.keyboard.press("escape")\n'
              + 'await app.waitUntil(() => app.value("id:timestamp-date-input")==="")\n')
        steps('await app.press("id:tools-home")\n'
              'await app.waitFor("id:tools-open-Timestamp")\n'
              'await app.press("id:tools-open-Timestamp")\n'
              'await app.waitFor("id:timestamp-to-date-input")\n'
              'expect(app.value("id:timestamp-to-date-input")).toBe("")\n'
              'expect(app.value("id:timestamp-date-input")).toBe("")\n'
              'expect(app.accessibility("id:timestamp-to-date-unit")?.description ?? app.texts().includes("Second")).toBeTruthy()\n')
    assert json.loads((home / "tools" / "app.tools.json").read_text())["like"] == ["Timestamp"]
    print(f"Timestamp Conversion through Tools passed at {args.width} points in {args.timezone}.")
