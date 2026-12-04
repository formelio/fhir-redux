use crate::codes::LinkRelationType;
use crate::r5::types;
use crate::resources::{
    Basic, CarePlan, CareTeam, Organization, Patient, PlanDefinition, Practitioner, PractitionerRole,
    QuestionnaireResponse, ServiceRequest, Task,
};
use crate::types::{CodeableConcept, Coding, Extension, Meta, Period, Reference};
use crate::{codes, resource, type_struct};

type_struct!(ActivityDefinition {
    pub id: Option<String>,
    pub meta: Option<Meta>,
    pub extension: Vec<Extension>,
    pub status: codes::PublicationStatus,
    pub kind: Option<String>,
    pub intent: Option<codes::RequestIntent>,
});

type_struct!(Bundle {
    pub id: String,
    pub r#type: codes::BundleType,
    pub link: Vec<types::BundleLink>,
    pub entry: Vec<types::BundleEntry>,
});

impl Bundle {
    pub fn consents(&self) -> impl Iterator<Item = &Consent> {
        self.entry.iter().filter_map(|entry| match &entry.resource {
            Resource::Consent(consent) => Some(consent),
            _ => None,
        })
    }

    pub fn next(&self) -> Option<String> {
        self.link.iter().find(|link| link.relation == LinkRelationType::Next).map(|link| link.url.clone())
    }
}

type_struct!(Consent {
    pub id: Option<String>,
    pub meta: Option<Meta>,
    pub status: codes::ConsentState,
    pub subject: Option<Reference>,
    pub manager: Vec<Reference>,
    pub provision: Vec<ConsentProvision>,
});

type_struct!(ConsentProvision {
    pub actor: Vec<ConsentProvisionActor>,
    pub period: Option<Period>,
    pub purpose: Vec<Coding>,
});

type_struct!(ConsentProvisionActor {
    pub extension: Vec<Extension>,
    pub role: CodeableConcept,
    pub reference: Reference,
});

resource!([
    ActivityDefinition,
    Basic,
    Bundle,
    CarePlan,
    CareTeam,
    Consent,
    Organization,
    Patient,
    PlanDefinition,
    Practitioner,
    PractitionerRole,
    QuestionnaireResponse,
    ServiceRequest,
    Task,
]);
