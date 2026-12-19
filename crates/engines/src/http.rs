//! HTTP derrière un trait : les moteurs ne parlent pas à `ureq` directement, pour que les tests n'aient besoin d'aucun réseau.

use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Method {
    Get,
    Post,
    Head,
}

/// Une requête. Son corps peut contenir une dictée ou une sélection, ses en-têtes une clé, son adresse les mots du dictionnaire (Deepgram) :
/// `Debug` ne montre ni le corps, ni la valeur des en-têtes, ni ce qui suit le `?` de l'adresse (un `{:?}` oublié ne fuit rien).
#[derive(Clone)]
pub struct HttpRequest {
    pub method: Method,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
    pub timeout: Duration,
    /// Suivre une redirection (3xx) vers une autre adresse. Faux pour la reformulation d'une sélection : la requête ne part que vers
    /// l'adresse contrôlée, et une redirection est une erreur.
    pub follow_redirects: bool,
}

impl std::fmt::Debug for HttpRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let url = self.url.split_once('?').map_or(self.url.clone(), |(path, _)| format!("{path}?…"));
        let headers: Vec<&str> = self.headers.iter().map(|(name, _)| name.as_str()).collect();
        f.debug_struct("HttpRequest")
            .field("method", &self.method)
            .field("url", &url)
            .field("headers", &headers)
            .field("body", &format_args!("<{} octets>", self.body.len()))
            .field("timeout", &self.timeout)
            .field("follow_redirects", &self.follow_redirects)
            .finish()
    }
}

impl HttpRequest {
    pub fn get(url: impl Into<String>, timeout: Duration) -> Self {
        Self { method: Method::Get, url: url.into(), headers: Vec::new(), body: Vec::new(), timeout, follow_redirects: true }
    }

    pub fn post(url: impl Into<String>, body: Vec<u8>, timeout: Duration) -> Self {
        Self { method: Method::Post, url: url.into(), headers: Vec::new(), body, timeout, follow_redirects: true }
    }

    pub fn header(mut self, name: &str, value: impl Into<String>) -> Self {
        self.headers.push((name.to_string(), value.into()));
        self
    }

    /// Aucune redirection suivie : une réponse 3xx est rendue telle quelle (donc une erreur pour `send`).
    pub fn without_redirects(mut self) -> Self {
        self.follow_redirects = false;
        self
    }
}

#[derive(Clone)]
pub struct HttpResponse {
    pub status: u16,
    pub body: Vec<u8>,
}

/// Le corps peut porter la réponse du modèle (la sélection reformulée, la dictée) : `Debug` n'en montre que la taille.
impl std::fmt::Debug for HttpResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HttpResponse").field("status", &self.status).field("body_bytes", &self.body.len()).finish()
    }
}

/// Le serveur n'a pas répondu (réseau coupé, port fermé, délai dépassé). Un code 4xx ou 5xx n'est **pas** une erreur ici.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkError(pub String);

pub trait Http: Send + Sync {
    fn send(&self, request: HttpRequest) -> Result<HttpResponse, NetworkError>;
}

/// Le vrai réseau. `strict` ne suit aucune redirection (requêtes `without_redirects`).
pub struct UreqHttp {
    agent: ureq::Agent,
    strict: ureq::Agent,
}

impl Default for UreqHttp {
    fn default() -> Self {
        Self { agent: ureq::AgentBuilder::new().build(), strict: ureq::AgentBuilder::new().redirects(0).build() }
    }
}

impl Http for UreqHttp {
    fn send(&self, request: HttpRequest) -> Result<HttpResponse, NetworkError> {
        let method = match request.method {
            Method::Get => "GET",
            Method::Post => "POST",
            Method::Head => "HEAD",
        };
        let agent = if request.follow_redirects { &self.agent } else { &self.strict };
        let mut call = agent.request(method, &request.url).timeout(request.timeout);
        for (name, value) in &request.headers {
            call = call.set(name, value);
        }
        let result = if request.body.is_empty() && request.method != Method::Post { call.call() } else { call.send_bytes(&request.body) };
        let response = match result {
            Ok(r) => r,
            // 4xx et 5xx : une réponse comme une autre, que l'appelant interprète.
            Err(ureq::Error::Status(_, r)) => r,
            Err(e) => return Err(NetworkError(e.to_string())),
        };
        let status = response.status();
        let mut body = Vec::new();
        std::io::Read::read_to_end(&mut response.into_reader(), &mut body).map_err(|e| NetworkError(e.to_string()))?;
        Ok(HttpResponse { status, body })
    }
}

/// Dernier rempart du hors ligne strict (D4, D6) : enveloppe un `Http` et, tant que le réglage est coché (relu à **chaque** requête, donc
/// aussi s'il change pendant une dictée), refuse toute requête dont l'hôte n'est pas cet ordinateur et ne suit plus aucune redirection (un
/// serveur local ne peut pas renvoyer vers l'extérieur). Les moteurs refusent déjà d'eux-mêmes avec un message précis
/// (`scriibe_core::offline`) ; cette garde n'existe que pour qu'un chemin oublié ne puisse pas faire partir une requête. Réglage décoché :
/// transparente.
/// Consigne au journal chaque échange qui échoue, avec la cause réseau que les messages de la page résument. Ni corps de requête ni
/// corps de réponse (ils peuvent porter le texte dicté), ni paramètres d'adresse (Deepgram y met les mots du dictionnaire). Les
/// interrogations d'état (`/`, `/health`) échouent normalement pendant un démarrage : elles sont tues.
pub struct LoggedHttp {
    inner: std::sync::Arc<dyn Http>,
    log: std::sync::Arc<dyn crate::runtime::Log>,
}

impl LoggedHttp {
    pub fn new(inner: std::sync::Arc<dyn Http>, log: std::sync::Arc<dyn crate::runtime::Log>) -> Self {
        Self { inner, log }
    }
}

/// Retire les paramètres (`?…`) des adresses citées dans un texte.
pub fn without_queries(text: &str) -> String {
    let mut out = String::new();
    let mut skipping = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if skipping && (c.is_whitespace() || (c == ':' && chars.peek().is_some_and(|n| n.is_whitespace()))) {
            skipping = false;
        }
        if c == '?' {
            skipping = true;
        }
        if !skipping {
            out.push(c);
        }
    }
    out
}

impl Http for LoggedHttp {
    fn send(&self, request: HttpRequest) -> Result<HttpResponse, NetworkError> {
        let url = without_queries(&request.url);
        let ping = request.method == Method::Get && (url.ends_with("/health") || url.ends_with('/'));
        let started = std::time::Instant::now();
        let result = self.inner.send(request);
        if !ping {
            let after = started.elapsed().as_secs_f64();
            match &result {
                Err(e) => self.log.write(&format!("réseau: échec vers {url} après {after:.2} s : {}", without_queries(&e.0))),
                Ok(r) if r.status >= 400 => self.log.write(&format!("réseau: réponse {} de {url} après {after:.2} s", r.status)),
                Ok(_) => {}
            }
        }
        result
    }
}

pub struct OfflineGuard {
    inner: std::sync::Arc<dyn Http>,
    strict: std::sync::Arc<dyn Fn() -> bool + Send + Sync>,
}

impl OfflineGuard {
    pub fn new(inner: std::sync::Arc<dyn Http>, strict: std::sync::Arc<dyn Fn() -> bool + Send + Sync>) -> Self {
        Self { inner, strict }
    }
}

impl Http for OfflineGuard {
    fn send(&self, mut request: HttpRequest) -> Result<HttpResponse, NetworkError> {
        if (self.strict)() {
            // La requête (`?…`) ne change pas l'hôte : on ne juge que ce qui précède.
            let target = request.url.split(['?', '#']).next().unwrap_or("");
            if !scriibe_core::rewrite::is_loopback_address(target) {
                return Err(NetworkError(scriibe_core::offline::CONNECTION.to_string()));
            }
            request.follow_redirects = false;
        }
        self.inner.send(request)
    }
}

/// Une erreur d'un service, avec un message prêt à afficher.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServiceError {
    pub message: String,
    pub status: Option<u16>,
}

impl ServiceError {
    pub fn new(message: impl Into<String>) -> Self {
        Self { message: message.into(), status: None }
    }
}

impl std::fmt::Display for ServiceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ServiceError {}

/// Envoie la requête et traduit les échecs en messages clairs. `local` : le service tourne sur cet ordinateur.
pub fn send(http: &dyn Http, request: HttpRequest, service: &str, local: bool) -> Result<Vec<u8>, ServiceError> {
    let response = http.send(request).map_err(|_| {
        ServiceError::new(if !local {
            format!("{service} injoignable (réseau)")
        } else if service == "llama.cpp" {
            format!("llama.cpp ne répond pas ({} le relance à la prochaine dictée)", crate::APP_NAME)
        } else {
            format!("{service} ne répond pas — lance-le sur cet ordinateur")
        })
    })?;
    if (200..300).contains(&response.status) {
        return Ok(response.body);
    }
    let status = Some(response.status);
    let message = match response.status {
        401 | 403 => format!("Clé {service} refusée"),
        402 => format!("Crédit {service} épuisé"),
        429 => format!("{service} : trop de requêtes"),
        other => format!("{service} : erreur {other}"),
    };
    Err(ServiceError { message, status })
}

#[cfg(test)]
mod logged_tests {
    #[test]
    fn a_logged_address_never_keeps_its_query() {
        let text = "https://api.example.com/v1/listen?keyterm=Secret%20Mot&x=1: connexion refusée";
        assert_eq!(super::without_queries(text), "https://api.example.com/v1/listen: connexion refusée");
    }
}
