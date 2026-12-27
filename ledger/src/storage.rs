use async_trait::async_trait;
use std::collections::HashMap;
use thiserror::Error;

use crate::crdt::{DeltaMutator, NodeId, RobotState, VersionVector};
use crate::state::ZoneState;

#[derive(Error, Debug)]
pub enum StorageError {
    #[error("Connection error: {0}")]
    Connection(String),
    #[error("Not found: {0}")]
    NotFound(String),
    #[error("Serialization error: {0}")]
    Serialization(String),
    #[error("Conflict: {0}")]
    Conflict(String),
    #[error("Timeout: {0}")]
    Timeout(String),
    #[error("{0} storage backend is not implemented")]
    Unsupported(&'static str),
}

pub type Result<T> = std::result::Result<T, StorageError>;

#[async_trait]
pub trait StorageBackend: Send + Sync {
    async fn connect(&mut self) -> Result<()>;
    async fn disconnect(&mut self) -> Result<()>;

    async fn save_robot_state(&mut self, robot_id: &str, state: &RobotState) -> Result<()>;
    async fn get_robot_state(&mut self, robot_id: &str) -> Result<Option<RobotState>>;
    async fn delete_robot_state(&mut self, robot_id: &str) -> Result<()>;
    async fn list_robots(&mut self) -> Result<Vec<String>>;

    async fn save_zone(&mut self, zone_id: &str, state: &ZoneState) -> Result<()>;
    async fn get_zone(&mut self, zone_id: &str) -> Result<Option<ZoneState>>;
    async fn list_zones(&mut self) -> Result<Vec<String>>;

    async fn append_delta(&mut self, robot_id: &str, delta: &DeltaMutator) -> Result<()>;
    async fn get_deltas(&mut self, robot_id: &str, since_version: u64) -> Result<Vec<DeltaMutator>>;

    async fn save_version_vector(&mut self, robot_id: &str, vv: &VersionVector) -> Result<()>;
    async fn get_version_vector(&mut self, robot_id: &str) -> Result<Option<VersionVector>>;

    async fn publish_state_update(&mut self, robot_id: &str, state: &RobotState) -> Result<()>;
    async fn subscribe_state_updates(&mut self) -> Result<Box<dyn StateUpdateSubscriber>>;
}

pub trait StateUpdateSubscriber: Send {
    fn receive(&self) -> Option<(String, RobotState)>;
}

pub struct InMemoryBackend {
    states: HashMap<String, RobotState>,
    zones: HashMap<String, ZoneState>,
    deltas: HashMap<String, Vec<DeltaMutator>>,
    version_vectors: HashMap<String, VersionVector>,
    node_id: NodeId,
}

impl InMemoryBackend {
    pub fn new(node_id: NodeId) -> Self {
        Self {
            states: HashMap::new(),
            zones: HashMap::new(),
            deltas: HashMap::new(),
            version_vectors: HashMap::new(),
            node_id,
        }
    }
}

#[async_trait]
impl StorageBackend for InMemoryBackend {
    async fn connect(&mut self) -> Result<()> {
        Ok(())
    }

    async fn disconnect(&mut self) -> Result<()> {
        Ok(())
    }

    async fn save_robot_state(&mut self, robot_id: &str, state: &RobotState) -> Result<()> {
        self.states.insert(robot_id.to_string(), state.clone());
        Ok(())
    }

    async fn get_robot_state(&mut self, robot_id: &str) -> Result<Option<RobotState>> {
        Ok(self.states.get(robot_id).cloned())
    }

    async fn delete_robot_state(&mut self, robot_id: &str) -> Result<()> {
        self.states.remove(robot_id);
        Ok(())
    }

    async fn list_robots(&mut self) -> Result<Vec<String>> {
        Ok(self.states.keys().cloned().collect())
    }

    async fn save_zone(&mut self, zone_id: &str, state: &ZoneState) -> Result<()> {
        self.zones.insert(zone_id.to_string(), state.clone());
        Ok(())
    }

    async fn get_zone(&mut self, zone_id: &str) -> Result<Option<ZoneState>> {
        Ok(self.zones.get(zone_id).cloned())
    }

    async fn list_zones(&mut self) -> Result<Vec<String>> {
        Ok(self.zones.keys().cloned().collect())
    }

    async fn append_delta(&mut self, robot_id: &str, delta: &DeltaMutator) -> Result<()> {
        self.deltas.entry(robot_id.to_string()).or_insert_with(Vec::new).push(delta.clone());
        Ok(())
    }

    async fn get_deltas(&mut self, robot_id: &str, since_version: u64) -> Result<Vec<DeltaMutator>> {
        Ok(self.deltas.get(robot_id).map(|v| v.clone()).unwrap_or_default())
    }

    async fn save_version_vector(&mut self, robot_id: &str, vv: &VersionVector) -> Result<()> {
        self.version_vectors.insert(robot_id.to_string(), vv.clone());
        Ok(())
    }

    async fn get_version_vector(&mut self, robot_id: &str) -> Result<Option<VersionVector>> {
        Ok(self.version_vectors.get(robot_id).cloned())
    }

    async fn publish_state_update(&mut self, _robot_id: &str, _state: &RobotState) -> Result<()> {
        Ok(())
    }

    async fn subscribe_state_updates(&mut self) -> Result<Box<dyn StateUpdateSubscriber>> {
        struct DummySubscriber;
        impl StateUpdateSubscriber for DummySubscriber {
            fn receive(&self) -> Option<(String, RobotState)> { None }
        }
        Ok(Box::new(DummySubscriber))
    }
}

pub struct RedisBackend {
    connection_string: String,
    prefix: String,
    node_id: NodeId,
}

impl RedisBackend {
    pub fn new(connection_string: String, node_id: NodeId) -> Self {
        Self {
            connection_string,
            prefix: "pcp:ledger:".to_string(),
            node_id,
        }
    }
}

pub struct EtcdBackend {
    endpoints: Vec<String>,
    prefix: String,
    node_id: NodeId,
}

impl EtcdBackend {
    pub fn new(endpoints: Vec<String>, node_id: NodeId) -> Self {
        Self {
            endpoints,
            prefix: "pcp/ledger/".to_string(),
            node_id,
        }
    }
}

macro_rules! unsupported_backend {
    ($backend:ty, $name:literal) => {
        #[async_trait]
        impl StorageBackend for $backend {
            async fn connect(&mut self) -> Result<()> {
                Err(StorageError::Unsupported($name))
            }
            async fn disconnect(&mut self) -> Result<()> {
                Err(StorageError::Unsupported($name))
            }
            async fn save_robot_state(&mut self, _: &str, _: &RobotState) -> Result<()> {
                Err(StorageError::Unsupported($name))
            }
            async fn get_robot_state(&mut self, _: &str) -> Result<Option<RobotState>> {
                Err(StorageError::Unsupported($name))
            }
            async fn delete_robot_state(&mut self, _: &str) -> Result<()> {
                Err(StorageError::Unsupported($name))
            }
            async fn list_robots(&mut self) -> Result<Vec<String>> {
                Err(StorageError::Unsupported($name))
            }
            async fn save_zone(&mut self, _: &str, _: &ZoneState) -> Result<()> {
                Err(StorageError::Unsupported($name))
            }
            async fn get_zone(&mut self, _: &str) -> Result<Option<ZoneState>> {
                Err(StorageError::Unsupported($name))
            }
            async fn list_zones(&mut self) -> Result<Vec<String>> {
                Err(StorageError::Unsupported($name))
            }
            async fn append_delta(&mut self, _: &str, _: &DeltaMutator) -> Result<()> {
                Err(StorageError::Unsupported($name))
            }
            async fn get_deltas(&mut self, _: &str, _: u64) -> Result<Vec<DeltaMutator>> {
                Err(StorageError::Unsupported($name))
            }
            async fn save_version_vector(&mut self, _: &str, _: &VersionVector) -> Result<()> {
                Err(StorageError::Unsupported($name))
            }
            async fn get_version_vector(&mut self, _: &str) -> Result<Option<VersionVector>> {
                Err(StorageError::Unsupported($name))
            }
            async fn publish_state_update(&mut self, _: &str, _: &RobotState) -> Result<()> {
                Err(StorageError::Unsupported($name))
            }
            async fn subscribe_state_updates(&mut self) -> Result<Box<dyn StateUpdateSubscriber>> {
                Err(StorageError::Unsupported($name))
            }
        }
    };
}

unsupported_backend!(RedisBackend, "Redis");
unsupported_backend!(EtcdBackend, "etcd");

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::ZoneBounds;

    async fn assert_unsupported(backend: &mut dyn StorageBackend, name: &'static str) {
        let state = RobotState::new("robot".to_string(), NodeId::new("node".to_string()));
        let zone = ZoneState::new("zone".to_string(), ZoneBounds::default());
        let delta = DeltaMutator::Delete {
            robot_id: "robot".to_string(),
            timestamp: chrono::Utc::now(),
        };
        let vector = VersionVector::new();

        macro_rules! rejects {
            ($operation:expr) => {
                assert!(matches!(
                    $operation.await,
                    Err(StorageError::Unsupported(actual)) if actual == name
                ));
            };
        }
        rejects!(backend.connect());
        rejects!(backend.disconnect());
        rejects!(backend.save_robot_state("robot", &state));
        rejects!(backend.get_robot_state("robot"));
        rejects!(backend.delete_robot_state("robot"));
        rejects!(backend.list_robots());
        rejects!(backend.save_zone("zone", &zone));
        rejects!(backend.get_zone("zone"));
        rejects!(backend.list_zones());
        rejects!(backend.append_delta("robot", &delta));
        rejects!(backend.get_deltas("robot", 0));
        rejects!(backend.save_version_vector("robot", &vector));
        rejects!(backend.get_version_vector("robot"));
        rejects!(backend.publish_state_update("robot", &state));
        rejects!(backend.subscribe_state_updates());
    }

    #[tokio::test]
    async fn external_backends_never_report_success() {
        let node = NodeId::new("node".to_string());
        assert_unsupported(
            &mut RedisBackend::new("redis://localhost".to_string(), node.clone()),
            "Redis",
        ).await;
        assert_unsupported(
            &mut EtcdBackend::new(vec!["localhost".to_string()], node),
            "etcd",
        ).await;
    }
}