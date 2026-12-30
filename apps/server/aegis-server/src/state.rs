//! Shared state injected into every handler via `axum::extract::State`.

use std::sync::Arc;

/// Shared state injected into every handler.
///
/// Cloned per worker task (axum's `State<T>: Clone` requires it);
/// all services are `Arc`, so the clone is cheap.
#[derive(Clone)]
pub struct AppState {
    pub auth: Arc<dyn apis::auth::AuthService>,
    pub user: Arc<dyn apis::user::UserService>,
    pub project: Arc<dyn apis::project::ProjectService>,
    pub terminology: Arc<dyn apis::terminology::TerminologyService>,
    pub domain_model: Arc<dyn apis::domain_model::DomainModelService>,
    pub mission: Arc<dyn apis::mission::MissionService>,
    pub crf: Arc<dyn apis::crf::CrfService>,
    pub sdtm_project: Arc<dyn apis::sdtm_project::SdtmProjectService>,
    pub structures: Arc<dyn apis::structures::StructureService>,
    /// The workload of every user in the system: the CRF forms they
    /// are waiting on, and the projects they lead.
    pub workload: Arc<dyn apis::workload::WorkloadService>,
    /// The conversation tree. Scoped to the caller on every read and
    /// write.
    pub agent_conversations: Arc<dyn apis::agent::ConversationService>,
    /// The application's LLM credentials. Shared by everyone; writing
    /// one requires the admin or root role.
    pub agent_credentials: Arc<dyn apis::agent::CredentialService>,
    /// The application's custom agents. Shared by everyone; writing one
    /// requires the admin or root role.
    pub agent_custom_agents: Arc<dyn apis::agent::CustomAgentService>,
    /// The application's registered tools — the record of the tools the
    /// client apps offer. Shared by everyone; writing one requires the
    /// admin or root role.
    pub agent_registered_tools: Arc<dyn apis::agent::RegisteredToolService>,
    /// The work the agent is set to do inside a project. Writing one
    /// requires the leader of that project; reading one is open.
    pub agent_missions: Arc<dyn apis::agent::AgentMissionService>,
    pub log_ingestor: Arc<logging_utils::LogIngestor>,
}

pub mod test_support;
