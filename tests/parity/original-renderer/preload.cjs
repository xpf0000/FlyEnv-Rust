const { contextBridge, ipcRenderer } = require("electron")
contextBridge.exposeInMainWorld("proofFiles", {
  exists: (file) => ipcRenderer.invoke("proof-file", "exists", file),
  read: (file) => ipcRenderer.invoke("proof-file", "read", file),
  write: (file, value) => ipcRenderer.invoke("proof-file", "write", file, value),
  reveal: file => ipcRenderer.invoke("proof-file", "reveal", file),
  watch: (file, cb) => {
    const observer = (_event, which) => {
      if (file === which) cb()
    }
    ipcRenderer.on("proof-change", observer)
    return () => ipcRenderer.off("proof-change", observer)
  },
})
