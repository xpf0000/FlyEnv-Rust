import { expect, test } from "nsh/test"
import {
  compose,
  formatBytes,
  formatTime,
  initialForm,
  presets,
  pullName,
  tarName,
  versions,
} from "../../src/modules/Podman/Resources/Model"

test("Podman image presets follow imageAdd.vue rather than unused catalog entries", () => {
  expect(presets.map((group) => group.items.length)).toEqual([5, 10, 4, 3, 1, 1, 2])
  const images = Object.fromEntries(presets.flatMap((group) => group.items.map((item) => [item.name, item.image])))
  expect(images).toMatchObject({
    apache: "httpd",
    golang: "golang",
    postgresql: "postgres",
    mongodb: "mongo",
    mailpit: "axllent/mailpit",
    etcd: "quay.io/coreos/etcd",
    java: "openjdk",
    bun: "oven/bun",
    deno: "denoland/deno",
    meilisearch: "getmeili/meilisearch",
  })
  expect(versions("php", { php: ["8.4", "latest"] })).toEqual([
    { tag: "latest", value: "php:latest-fpm" },
    { tag: "8.4", value: "php:8.4-fpm" },
  ])
  expect(versions("httpd", {})).toEqual([{ tag: "latest", value: "httpd:latest" }])
  expect(pullName("", "httpd:latest")).toBe("httpd:latest")
  expect(pullName("registry.example:5000/", "my/app:dev")).toBe("registry.example:5000/my/app:dev")
})

test("Podman export uses the first tag and display values match the Vue fallback rules", () => {
  const image = {
    id: "1234",
    names: ["docker.io/library/alpine:3.20", "localhost/test:3"],
    tag: "",
    size: 8192000,
    created: "",
  }
  expect(tarName(image)).toBe("docker.io-library-alpine-3.20.tar")
  expect(tarName({ ...image, names: [] })).toBe("1234.tar")
  expect(formatBytes(0)).toBe("0 Bytes")
  expect(formatBytes(image.size)).toBe("7.81 MB")
  expect(formatTime("0001-01-01T00:00:00Z")).toBe("-")
  expect(formatTime()).toBe("-")
  expect(formatTime("invalid")).toBe("-")
})

test("Podman container preview and save preserve mappings, image ID, quoting and empty argv", () => {
  const form = {
    ...initialForm(),
    dir: "/tmp/Podman Test/docker-compose.yml",
    name: "sample",
    image: "sha256:ab",
    command: "sh -c",
    args: '"echo hello world" --name \'a b\' ""',
    tty: true,
    interactive: true,
    restart: "unless-stopped",
    ports: [{ id: 0, inside: "80", outside: "8080" }],
    volumes: [{ id: 1, inside: "/site", outside: "/Users/test/Site Files" }],
    env: [{ id: 2, inside: "GREETING", outside: "hello world" }],
  }
  expect(compose(form)).toEqual({
    services: {
      sample: {
        image: "sha256:ab",
        container_name: "sample",
        ports: ["8080:80"],
        volumes: [{ type: "bind", source: "/Users/test/Site Files", target: "/site", read_only: false }],
        environment: { GREETING: "hello world" },
        network_mode: "bridge",
        tty: true,
        stdin_open: true,
        restart: "unless-stopped",
        command: ["sh", "-c", "echo hello world", "--name", "a b", ""],
      },
    },
  })
  expect(() => compose({ ...form, args: '"unterminated' })).toThrow("quotes")
})

test("Podman names custom networks explicitly and keeps standalone network modes exclusive", () => {
  const f = { ...initialForm(), name: "worker", image: "image-id", networkName: "queue" }
  const document = compose(f)
  expect(document.networks).toEqual({ queue: { name: "queue" } })
  expect(document.services.worker).toMatchObject({ networks: ["queue"] })
  expect("network_mode" in document.services.worker).toBe(false)
  expect("command" in document.services.worker).toBe(false)
  expect(() => compose({ ...f, networkMode: "host" })).toThrow("network")
  expect(compose({ ...f, networkName: "", networkMode: "none" }).services.worker).toMatchObject({
    network_mode: "none",
  })
})
