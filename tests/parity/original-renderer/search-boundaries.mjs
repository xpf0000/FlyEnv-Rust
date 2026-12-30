({
  name: "search-engines-read-only",
  enforce: "pre",
  config(config) {
    config.resolve.alias.unshift(
      { find: "@/core/ASide", replacement: installedAdapters },
      { find: "@/util/IPC", replacement: installedAdapters },
      { find: "@/components/ServiceManager/EXT/store", replacement: installedAdapters },
    )
  },
  transform(code, id) {
    // Extract the pinned computed properties and hover handlers. Never run
    // the app-level IPC, router, watchers or other service lifecycle hooks.
    if (id.endsWith("/bun-deno-adapters.mjs")) {
      const source = readFileSync(resolve("src/render/core/ASide.ts"), "utf8")
      const from = source.indexOf("  const currentVersion =")
      const to = source.indexOf("  const showItem =", from)
      if (from < 0 || to < 0 || !code.includes("/* selected service */")) throw Error("Unexpected ASide state")
      return code.replace("/* selected service */", () => source.slice(from, to))
    }
    if (!id.endsWith("/src/render/components/Aside/Index.vue")) return
    const start = code.indexOf('<script lang="ts" setup>')
    const from = code.indexOf("  const expandEnable =", start)
    const to = code.indexOf("  watch([() => appStore.asideExpanded,", from)
    if (start < 0 || from < 0 || to < 0 || !code.trimEnd().endsWith("</script>")) throw Error("Unexpected Aside layout")
    return code.slice(0, start) + `<script lang="ts">
      import { computed, ref } from "vue"
      import { sidebarModel } from "@proof/service-page"
      export default { props: { compact: Boolean }, setup(props) {
        const model = sidebarModel(props.compact)
        const { appStore } = model
        const canExpand = ref(innerWidth >= 960)
        ${code.slice(from, to)}
        return { ...model, expandEnable, onMenuMouseOver, onMenuMouseLeave,
          sidebarTooltipVisible, sidebarTooltipText, sidebarTooltipRef }
      } }
    </script>`
  },
  resolveId(id, from = "") {
    if (from.includes("/ServiceManager/index.vue") && id === "./setup" ||
        from.includes("/ServiceManager/EXT/index.vue") && id === "./store" ||
        from.includes("/MeiliSearch/") && id === "./setup" ||
        from.includes("/MeiliSearch/Index.vue") && id === "@/util/File" ||
        id.endsWith("/ModuleCustomer") || id.endsWith("Module/ModuleStaticItem")) return installedAdapters
    if (from.includes("/ServiceManager/EXT/index.vue") && id.endsWith("/Pgsql/extension.vue"))
      return "\0unmounted-version-tab"
  },
})
