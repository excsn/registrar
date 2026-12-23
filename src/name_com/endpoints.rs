//! Contains all API endpoint constants for Name.com.
//! Note: Paths that require parameters like a domain name are treated as prefixes.


// --- Core API v1 Endpoints ---

pub const HELLO: &str = "/core/v1/hello";

pub const CORE_V1_DOMAINS_PREFIX: &str = "/core/v1/domains";
pub const CORE_V1_RECORDS_SUFFIX: &str = "/records"; // Appended to CORE_V1_DOMAINS_PREFIX path
pub const CORE_V1_DNSSEC_SUFFIX: &str = "/dnssec"; // Appended to CORE_V1_DOMAINS_PREFIX path
pub const CORE_V1_URL_FORWARDING_SUFFIX: &str = "/url/forwarding"; // Appended to CORE_V1_DOMAINS_PREFIX path
pub const CORE_V1_VANITY_NS_SUFFIX: &str = "/vanity_nameservers"; // Appended to CORE_V1_DOMAINS_PREFIX path

// --- Core API v1 Actions (appended to domain paths) ---
pub const CORE_V1_ACTION_GET_AUTH_CODE: &str = ":getAuthCode";
pub const CORE_V1_ACTION_SET_NAMESERVERS: &str = ":setNameservers";
pub const CORE_V1_ACTION_CHECK_AVAILABILITY: &str = ":checkAvailability";
pub const CORE_V1_ACTION_GET_PRICING: &str = ":getPricing";
pub const CORE_V1_ACTION_PURCHASE_PRIVACY: &str = ":purchasePrivacy";
pub const CORE_V1_ACTION_RENEW: &str = ":renew";
pub const CORE_V1_ACTION_SET_CONTACTS: &str = ":setContacts";
pub const CORE_V1_ACTION_SEARCH: &str = ":search";
pub const CORE_V1_ACTION_CANCEL: &str = ":cancel";
pub const CORE_V1_ACTION_RESEND: &str = ":resend";

pub const CORE_V1_EMAIL_FORWARDING_SUFFIX: &str = "/email/forwarding"; // Appended to CORE_V1_DOMAINS_PREFIX path
pub const CORE_V1_URL_FORWARDING_BY_DOMAIN_PREFIX: &str = "/core/v1/urlforwarding";

pub const CORE_V1_ACCOUNT_BALANCE: &str = "/core/v1/accountinfo/balance";
pub const CORE_V1_ACCOUNTS: &str = "/core/v1/accounts";
pub const CORE_V1_CONTACTS_UNVERIFIED: &str = "/core/v1/contacts/unverified";
pub const CORE_V1_CONTACTS_VERIFY_PREFIX: &str = "/core/v1/contacts/verify";
pub const CORE_V1_DOMAIN_CLAIMS_PREFIX: &str = "/core/v1/domaininfo/claims";
pub const CORE_V1_TLD_REQUIREMENTS_PREFIX: &str = "/core/v1/domaininfo/requirements";
pub const CORE_V1_TLD_REQUIREMENTS_V2_PREFIX: &str = "/core/v1/domaininfo/requirementsV2";
pub const CORE_V1_NOTIFICATIONS: &str = "/core/v1/notifications";
pub const CORE_V1_ORDERS: &str = "/core/v1/orders";
pub const CORE_V1_REFUND: &str = "/core/v1/refund";
pub const CORE_V1_TLD_PRICING: &str = "/core/v1/tldpricing";
pub const CORE_V1_PREMIUM_DOMAINS: &str = "/core/v1/premiumdomainslist";
pub const CORE_V1_ZONE_CHECK: &str = "/core/v1/zonecheck";
pub const CORE_V1_TRANSFERS: &str = "/core/v1/transfers";
pub const CORE_V1_TRANSFERS_EXTERNAL_OUT_PREFIX: &str = "/core/v1/transfers/external/out";
pub const CORE_V1_TRANSFERS_INTERNAL_IN: &str = "/core/v1/transfers/internal/in";
pub const CORE_V1_TRANSFERS_ELIGIBILITY_PREFIX: &str = "/core/v1/transfers/eligibility";
