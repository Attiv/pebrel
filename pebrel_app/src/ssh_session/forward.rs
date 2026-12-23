use std::net::Ipv4Addr;

use tokio::net::TcpListener;
use tokio::task::{JoinHandle, JoinSet};

use super::{NoopSshEventHost, SessionError, SharedSession, SshDestination, authenticated_session};

/// Only forwarding unavailability is optional; transport/internal errors are fatal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ForwardFailureReason {
    Refused,
    Conflict,
}

/// Bounded summary of startup failures on one pane's acquired transport.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForwardWarning {
    pub remote_port: u16,
    pub local_port: u16,
    pub reason: ForwardFailureReason,
    pub failed_count: usize,
}

#[derive(Debug)]
pub(super) enum ForwardError {
    Refused(russh::Error),
    Conflict(u16),
    Fatal(SessionError),
}

impl ForwardError {
    pub(super) fn optional_reason(&self) -> Option<ForwardFailureReason> {
        match self {
            Self::Refused(_) => Some(ForwardFailureReason::Refused),
            Self::Conflict(_) => Some(ForwardFailureReason::Conflict),
            Self::Fatal(_) => None,
        }
    }
}

impl std::fmt::Display for ForwardError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Refused(error) => error.fmt(f),
            Self::Conflict(port) => {
                write!(f, "remote port {port} is already reserved for forwarding")
            },
            Self::Fatal(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for ForwardError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Refused(error) => Some(error),
            Self::Conflict(_) => None,
            Self::Fatal(error) => Some(error.as_ref()),
        }
    }
}

// Bound per-listener channel tasks and copy buffers; excess clients wait in the TCP backlog.
const MAX_CONNECTIONS: usize = 64;

pub(crate) struct LocalForward {
    local_port: u16,
    remote_port: u16,
    task: JoinHandle<()>,
}

pub(crate) enum PortForward {
    Local(LocalForward),
    Remote(RemoteForward),
}

impl PortForward {
    pub(crate) fn local_port(&self) -> u16 {
        match self {
            Self::Local(forward) => forward.local_port,
            Self::Remote(forward) => forward.local_port,
        }
    }

    pub(crate) fn remote_port(&self) -> u16 {
        match self {
            Self::Local(forward) => forward.remote_port,
            Self::Remote(forward) => forward.remote_port,
        }
    }

    pub(crate) fn is_remote(&self) -> bool {
        matches!(self, Self::Remote(_))
    }
}

struct RemoteForward {
    local_port: u16,
    remote_port: u16,
    _listener: super::remote_forward::Listener,
}

impl Drop for LocalForward {
    fn drop(&mut self) {
        self.task.abort();
    }
}

pub(crate) async fn open_local_forward(
    raw_destination: &str,
    local_port: u16,
    remote_port: u16,
) -> Result<PortForward, SessionError> {
    let profiles_path = crate::display::nebula_data_dir().join("ssh_profiles.json");
    let raw = raw_destination.to_owned();
    let (destination, profile) = tokio::task::spawn_blocking(move || {
        let destination = SshDestination::resolve(&raw)?;
        let profiles = crate::ssh_profiles::SshProfiles::load(&profiles_path)?;
        Ok::<_, std::io::Error>((destination, profiles.for_destination(&raw)))
    })
    .await
    .map_err(|error| format!("SSH 地址解析任务失败: {error}"))??;

    let session = authenticated_session(&destination, &profile, None::<&NoopSshEventHost>).await?;
    bind_forward(session, local_port, remote_port).await.map(PortForward::Local)
}

async fn bind_forward(
    session: SharedSession,
    local_port: u16,
    remote_port: u16,
) -> Result<LocalForward, SessionError> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, local_port)).await?;
    let local_port = listener.local_addr()?.port();
    let task = tokio::spawn(async move {
        let mut connections = JoinSet::new();
        let mut accept_error_logged = false;
        loop {
            tokio::select! {
                accepted = listener.accept(), if connections.len() < MAX_CONNECTIONS => {
                    match accepted {
                        Ok((mut local, peer)) => {
                            accept_error_logged = false;
                            let session = session.clone();
                            connections.spawn(async move {
                                let channel = super::lifecycle::network(
                                    "port-forward channel",
                                    session.channel_open_direct_tcpip(
                                        Ipv4Addr::LOCALHOST.to_string(),
                                        u32::from(remote_port),
                                        peer.ip().to_string(),
                                        u32::from(peer.port()),
                                    ),
                                )
                                .await?;
                                let mut remote = channel.into_stream();
                                tokio::io::copy_bidirectional(&mut local, &mut remote).await?;
                                Ok::<(), SessionError>(())
                            });
                        },
                        Err(error) => {
                            if !accept_error_logged {
                                log::warn!("SSH port-forward listener accept failed; retrying: {error}");
                                accept_error_logged = true;
                            }
                            // ponytail: retry at most once per second; add backoff if persistent errors warrant it.
                            tokio::time::sleep(std::time::Duration::from_secs(1)).await;
                        },
                    }
                },
                Some(result) = connections.join_next(), if !connections.is_empty() => {
                    match result {
                        Ok(Ok(())) => {},
                        Ok(Err(error)) => log::warn!("SSH port-forward connection failed: {error}"),
                        Err(error) => log::warn!("SSH port-forward task failed: {error}"),
                    }
                },
            }
        }
    });

    Ok(LocalForward { local_port, remote_port, task })
}

pub(crate) async fn open_remote_forward(
    raw_destination: &str,
    remote_port: u16,
    local_port: u16,
) -> Result<PortForward, SessionError> {
    let profiles_path = crate::display::nebula_data_dir().join("ssh_profiles.json");
    let raw = raw_destination.to_owned();
    let (destination, profile) = tokio::task::spawn_blocking(move || {
        let destination = SshDestination::resolve(&raw)?;
        let profiles = crate::ssh_profiles::SshProfiles::load(&profiles_path)?;
        Ok::<_, std::io::Error>((destination, profiles.for_destination(&raw)))
    })
    .await
    .map_err(|error| format!("SSH 地址解析任务失败: {error}"))??;

    let route = super::resolve_connection_route(&destination, &profile, 0, None).await?;
    let acquired =
        super::authenticated_route(&route, None::<&NoopSshEventHost>, false, true).await?;
    open_remote_forward_on(&acquired, remote_port, local_port).await.map_err(Into::into)
}

pub(super) async fn open_remote_forward_on(
    acquired: &super::AcquiredSession,
    remote_port: u16,
    local_port: u16,
) -> Result<PortForward, ForwardError> {
    let spec = super::RemoteForwardSpec::loopback(remote_port, local_port);
    let listener = super::remote_forward::Listener::open(acquired, &spec).await?;
    Ok(PortForward::Remote(RemoteForward { local_port, remote_port, _listener: listener }))
}

#[cfg(test)]
mod tests;
