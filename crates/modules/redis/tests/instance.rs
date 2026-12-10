use flyenv_module_api::module::{
    ConfigProvider, InstallationProvider, LogProvider, ServiceProvider,
};
use flyenv_module_api::service::{Phase, ServiceAction};
use flyenv_redis::RedisModule;
use std::{
    fs,
    io::{Read, Write},
    net::{Ipv4Addr, TcpListener, TcpStream},
    path::Path,
};

#[test]
fn validation_files_are_scoped_and_failed_saves_retain_the_last_revision() {
    let root = tempfile::tempdir().unwrap();
    let instance = RedisModule::open(root.path()).unwrap();
    let file = instance.read().unwrap();
    assert!(
        file.path
            .starts_with(root.path().canonicalize().unwrap().join("redis"))
    );
    assert!(!root.path().join("nginx").exists());
    assert!(instance.save("include /outside", &file.revision).is_err());
    assert_eq!(instance.read().unwrap().revision, file.revision);
    assert!(instance.read_log("../outside", None).is_err());
    assert!(
        instance
            .control(ServiceAction::Start, Some(Path::new("/bin/sh")))
            .is_err()
    );
    assert!(RedisModule::open(root.path()).is_err());
}

#[cfg(unix)]
#[test]
#[ignore = "requires an installed redis-server executable"]
fn real_redis_restarts_only_its_own_process_and_refuses_an_occupied_loopback_port() {
    let root = tempfile::tempdir().unwrap();
    let module = RedisModule::open(root.path()).unwrap();
    let binary = module.scan(&[]).unwrap().remove(0).bin;
    let original = module.read().unwrap();
    let reserved = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = reserved.local_addr().unwrap().port();
    let text = format!("bind 127.0.0.1\nport {port}\ntimeout 11\n");
    let edited = module.save(&text, &original.revision).unwrap();
    assert_ne!(edited.revision, original.revision);
    assert_eq!(
        module
            .control(ServiceAction::Start, Some(&binary))
            .unwrap_err()
            .code,
        "portInUse"
    );
    assert_eq!(module.status().unwrap().state, Phase::Error);
    drop(reserved);
    let first = module.control(ServiceAction::Start, Some(&binary)).unwrap();
    let manual = module
        .control(ServiceAction::Restart, Some(&binary))
        .unwrap();
    assert_eq!(manual.state, Phase::Running);
    assert_ne!(manual.pid, first.pid);
    let changed = text.replace("timeout 11", "timeout 23");
    let committed = module.save(&changed, &edited.revision).unwrap();
    let intent = ServiceAction::RestartSaved {
        generation: manual.generation,
    };
    let second = module.control(intent, Some(&binary)).unwrap();
    assert_eq!(second.state, Phase::Running);
    assert_ne!(manual.pid, second.pid);
    assert_eq!(
        module.control(intent, Some(&binary)).unwrap_err().code,
        "superseded"
    );
    let mut client = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
    client.write_all(b"*1\r\n$4\r\nPING\r\n").unwrap();
    let mut response = [0u8; 7];
    client.read_exact(&mut response).unwrap();
    assert_eq!(&response, b"+PONG\r\n");
    client
        .write_all(b"*3\r\n$6\r\nCONFIG\r\n$3\r\nGET\r\n$7\r\ntimeout\r\n")
        .unwrap();
    let reply = b"*2\r\n$7\r\ntimeout\r\n$2\r\n23\r\n";
    let mut response = vec![0; reply.len()];
    client.read_exact(&mut response).unwrap();
    assert_eq!(&response, reply);
    assert!(module.read_log("server", None).unwrap().exists);
    drop(module);
    assert!(TcpStream::connect((Ipv4Addr::LOCALHOST, port)).is_err());
    assert_eq!(fs::read_to_string(committed.path).unwrap(), changed);
}
