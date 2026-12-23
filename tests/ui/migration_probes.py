"""Shared NSH assertions for live_window steps. Call at the relevant UI transition."""
import json
from pathlib import Path


def top_error(localized_text, *, window_width=None):
    """Check the final public layer, including the absence of the old notification."""
    check = ('await app.waitFor("id:message-error",{timeout:20000})\n'
             'expect(app.count("id:message-error")).toBe(1)\n'
             'expect(app.count("id:notice-close")).toBe(0)\n'
             'expect(Math.abs(app.layout("id:message-error").y-16)<1).toBe(true)\n')
    if localized_text:
        check += f'expect(app.accessibility("id:message-error").label).toContain({json.dumps(localized_text)})\n'
    if window_width:
        check += ('expect(Math.abs(app.layout("id:message-error").x+app.layout("id:message-error").width/2'
                  f'-{window_width / 2})<1.5).toBe(true)\n')
    return check


def no_service_footer(stopped="已停止"):
    return (f'expect(app.texts().includes({json.dumps(stopped)})).toBe(false)\n'
            'expect(app.texts().some(s=>s.startsWith("PID "))).toBe(false)\n')


def download_frames(shots: Path, label="下载中"):
    """Run immediately after initiating one isolated Static transfer."""
    return (f'await app.waitUntil(()=>app.texts().includes({json.dumps(label + " 0 B")}))\n'
            f'await app.screenshot({json.dumps(str(shots / "starting.png"))})\n'
            'await app.waitUntil(()=>app.texts().some(s=>'
            f's.startsWith({json.dumps(label + " ")}) && /^[1-9][0-9]?%$/.test(s.slice({len(label)+1}))),'
            '{timeout:40000})\n'
            f'await app.screenshot({json.dumps(str(shots / "receiving.png"))})\n')


def unchanged_on_cancel(before, after, *, created):
    """Capture 'before' prior to the first user action, including all protected inputs."""
    if not before or before != after or any(created):
        raise AssertionError("cancel changed protected data or created a resource")


def check_batch(expected, actual, protected_before, protected_after):
    """Map output paths to decoded results, not just filenames or exit codes."""
    if not expected or actual != expected or protected_before != protected_after:
        raise AssertionError("batch outputs or protected inputs differ")


def nginx_brew_table():
    """The install guide may use brew-install only when the manager is absent."""
    return '''await app.waitFor("id:change-brew-nginx",{timeout:45000})
expect(app.count("id:change-brew-nginx")).toBe(1)
for (const action of ["version","install","uninstall","shell"]) {
  expect(app.count("id:brew-"+action)).toBe(0)
}
'''


def top_save_success():
    return '''await app.waitFor("id:notice-success")
expect(app.count("id:notice-close")).toBe(1)
expect(app.accessibility("id:notice-success").label).toBe("Success")
expect(app.texts().some(t => t.startsWith("Saved"))).toBe(false)
const toast = app.layout("id:notice-success")
expect(Math.abs(toast.y-16)<1 && Math.abs(toast.x+toast.width/2-600)<1.5).toBe(true)
'''
