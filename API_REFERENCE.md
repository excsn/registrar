# API Reference: registrar

Async clients for the Porkbun v3 and Name.com Core domain registrar APIs.

## Contents

* [1. Porkbun Client](#1-porkbun-client)
  * [`porkbun::Porkbun`](#porkbunporkbun)
* [2. Porkbun Sub-Clients](#2-porkbun-sub-clients)
  * [`porkbun::account::Account`](#porkbunaccountaccount)
  * [`porkbun::agents::Agents`](#porkbunagentsagents)
  * [`porkbun::api_keys::ApiKeys`](#porkbunapi_keysapikeys)
  * [`porkbun::cloudflare::Cloudflare`](#porkbuncloudflarecloudflare)
  * [`porkbun::dns::Dns`](#porkbundnsdns)
  * [`porkbun::domain::Domain`](#porkbundomaindomain)
  * [`porkbun::domains::Domains`](#porkbundomainsdomains)
  * [`porkbun::email::Email`](#porkbunemailemail)
  * [`porkbun::hosting::Hosting`](#porkbunhostinghosting)
  * [`porkbun::link_in_bio::LinkInBio`](#porkbunlink_in_biolinkinbio)
  * [`porkbun::market::Market`](#porkbunmarketmarket)
  * [`porkbun::mock::Mock`](#porkbunmockmock)
  * [`porkbun::sandbox::Sandbox`](#porkbunsandboxsandbox)
  * [`porkbun::ssl::Ssl`](#porkbunsslssl)
  * [`porkbun::webhooks::Webhooks`](#porkbunwebhookswebhooks)
* [3. Porkbun Types](#3-porkbun-types)
  * [`porkbun::types::Auth`](#porkbuntypesauth)
  * [`porkbun::types::StatusResponse`](#porkbuntypesstatusresponse)
  * [`porkbun::types::PingResponse`](#porkbuntypespingresponse)
  * [`porkbun::types::IpResponse`](#porkbuntypesipresponse)
  * [`porkbun::types::Coupon`](#porkbuntypescoupon)
  * [`porkbun::types::Payment`](#porkbuntypespayment)
  * [`porkbun::types::DryRunPreview`](#porkbuntypesdryrunpreview)
  * [`porkbun::types::TldPricing`](#porkbuntypestldpricing)
  * [`porkbun::types::PricingResponse`](#porkbuntypespricingresponse)
  * [`porkbun::account::types::Balance`](#porkbunaccounttypesbalance)
  * [`porkbun::account::types::ApiSettings`](#porkbunaccounttypesapisettings)
  * [`porkbun::account::types::SpendLimit`](#porkbunaccounttypesspendlimit)
  * [`porkbun::account::types::TopupLimit`](#porkbunaccounttypestopuplimit)
  * [`porkbun::account::types::ApiSettingsResponse`](#porkbunaccounttypesapisettingsresponse)
  * [`porkbun::account::types::Card`](#porkbunaccounttypescard)
  * [`porkbun::account::types::AutoTopup`](#porkbunaccounttypesautotopup)
  * [`porkbun::account::types::AutoTopupOptions`](#porkbunaccounttypesautotopupoptions)
  * [`porkbun::account::types::TopupOptions`](#porkbunaccounttypestopupoptions)
  * [`porkbun::account::types::TopupResponse`](#porkbunaccounttypestopupresponse)
  * [`porkbun::account::types::CryptoTopup`](#porkbunaccounttypescryptotopup)
  * [`porkbun::account::types::CryptoTopupStatus`](#porkbunaccounttypescryptotopupstatus)
  * [`porkbun::account::types::MppTopup`](#porkbunaccounttypesmpptopup)
  * [`porkbun::account::types::ListInvoicesOptions`](#porkbunaccounttypeslistinvoicesoptions)
  * [`porkbun::account::types::InvoiceSummary`](#porkbunaccounttypesinvoicesummary)
  * [`porkbun::account::types::InvoiceListResponse`](#porkbunaccounttypesinvoicelistresponse)
  * [`porkbun::account::types::BillTo`](#porkbunaccounttypesbillto)
  * [`porkbun::account::types::InvoiceItem`](#porkbunaccounttypesinvoiceitem)
  * [`porkbun::account::types::Invoice`](#porkbunaccounttypesinvoice)
  * [`porkbun::account::types::InvoicePdf`](#porkbunaccounttypesinvoicepdf)
  * [`porkbun::account::types::InviteOptions`](#porkbunaccounttypesinviteoptions)
  * [`porkbun::account::types::Invite`](#porkbunaccounttypesinvite)
  * [`porkbun::account::types::InviteStatus`](#porkbunaccounttypesinvitestatus)
  * [`porkbun::account::types::VerificationCode`](#porkbunaccounttypesverificationcode)
  * [`porkbun::account::types::VerificationResult`](#porkbunaccounttypesverificationresult)
  * [`porkbun::agents::types::AgentCapability`](#porkbunagentstypesagentcapability)
  * [`porkbun::agents::types::AgentRegistration`](#porkbunagentstypesagentregistration)
  * [`porkbun::agents::types::AgentDnsResult`](#porkbunagentstypesagentdnsresult)
  * [`porkbun::agents::types::AgentProgress`](#porkbunagentstypesagentprogress)
  * [`porkbun::agents::types::Agent`](#porkbunagentstypesagent)
  * [`porkbun::agents::types::AgentProofs`](#porkbunagentstypesagentproofs)
  * [`porkbun::agents::types::AgentLog`](#porkbunagentstypesagentlog)
  * [`porkbun::agents::types::AgentCheckStep`](#porkbunagentstypesagentcheckstep)
  * [`porkbun::agents::types::AgentCheck`](#porkbunagentstypesagentcheck)
  * [`porkbun::agents::types::AgentRevocation`](#porkbunagentstypesagentrevocation)
  * [`porkbun::agents::types::AgentRevoked`](#porkbunagentstypesagentrevoked)
  * [`porkbun::agents::types::AgentDnssec`](#porkbunagentstypesagentdnssec)
  * [`porkbun::agents::types::AgentSearchOptions`](#porkbunagentstypesagentsearchoptions)
  * [`porkbun::agents::types::AgentSearchResult`](#porkbunagentstypesagentsearchresult)
  * [`porkbun::agents::types::AgentSearchResponse`](#porkbunagentstypesagentsearchresponse)
  * [`porkbun::agents::types::AgentEndpoint`](#porkbunagentstypesagentendpoint)
  * [`porkbun::agents::types::LoggedCertificate`](#porkbunagentstypesloggedcertificate)
  * [`porkbun::agents::types::HostCheck`](#porkbunagentstypeshostcheck)
  * [`porkbun::agents::types::IdentityCertificate`](#porkbunagentstypesidentitycertificate)
  * [`porkbun::agents::types::AgentCertificates`](#porkbunagentstypesagentcertificates)
  * [`porkbun::agents::types::ManifestSigner`](#porkbunagentstypesmanifestsigner)
  * [`porkbun::agents::types::ManifestAgent`](#porkbunagentstypesmanifestagent)
  * [`porkbun::agents::types::ArtifactCheck`](#porkbunagentstypesartifactcheck)
  * [`porkbun::agents::types::ManifestCheck`](#porkbunagentstypesmanifestcheck)
  * [`porkbun::agents::types::ArtifactProvenance`](#porkbunagentstypesartifactprovenance)
  * [`porkbun::api_keys::types::ApiKeyRequestOptions`](#porkbunapi_keystypesapikeyrequestoptions)
  * [`porkbun::api_keys::types::ApiKeyRequest`](#porkbunapi_keystypesapikeyrequest)
  * [`porkbun::api_keys::types::ApiKeyGrant`](#porkbunapi_keystypesapikeygrant)
  * [`porkbun::api_keys::types::ApiKeyClaim`](#porkbunapi_keystypesapikeyclaim)
  * [`porkbun::api_keys::types::ApiKeyRevocation`](#porkbunapi_keystypesapikeyrevocation)
  * [`porkbun::api_keys::types::ApiKeyShareOptions`](#porkbunapi_keystypesapikeyshareoptions)
  * [`porkbun::api_keys::types::ApiKeyShareResponse`](#porkbunapi_keystypesapikeyshareresponse)
  * [`porkbun::api_keys::types::ApiKeyShare`](#porkbunapi_keystypesapikeyshare)
  * [`porkbun::cloudflare::types::ZoneSettingsOptions`](#porkbuncloudflaretypeszonesettingsoptions)
  * [`porkbun::cloudflare::types::CloudflareRecordOptions`](#porkbuncloudflaretypescloudflarerecordoptions)
  * [`porkbun::dns::types::DnsRecord`](#porkbundnstypesdnsrecord)
  * [`porkbun::dns::types::DnsRecordListResponse`](#porkbundnstypesdnsrecordlistresponse)
  * [`porkbun::dns::types::DnsRecordCreateOptions`](#porkbundnstypesdnsrecordcreateoptions)
  * [`porkbun::dns::types::DnsRecordCreateResponse`](#porkbundnstypesdnsrecordcreateresponse)
  * [`porkbun::dns::types::DnsRecordEditOptions`](#porkbundnstypesdnsrecordeditoptions)
  * [`porkbun::dns::types::DnsRecordBulkEditOptions`](#porkbundnstypesdnsrecordbulkeditoptions)
  * [`porkbun::dns::types::DnssecRecord`](#porkbundnstypesdnssecrecord)
  * [`porkbun::dns::types::DnssecRecordListResponse`](#porkbundnstypesdnssecrecordlistresponse)
  * [`porkbun::dns::types::ZoneRecord`](#porkbundnstypeszonerecord)
  * [`porkbun::dns::types::PreflightCheck`](#porkbundnstypespreflightcheck)
  * [`porkbun::dns::types::DnsPreflight`](#porkbundnstypesdnspreflight)
  * [`porkbun::dns::types::RestorePoint`](#porkbundnstypesrestorepoint)
  * [`porkbun::dns::types::DnsDiff`](#porkbundnstypesdnsdiff)
  * [`porkbun::dns::types::DnsRestoreOptions`](#porkbundnstypesdnsrestoreoptions)
  * [`porkbun::dns::types::RestoreFailure`](#porkbundnstypesrestorefailure)
  * [`porkbun::dns::types::DnsRestoreResponse`](#porkbundnstypesdnsrestoreresponse)
  * [`porkbun::dns::types::DnsImportResponse`](#porkbundnstypesdnsimportresponse)
  * [`porkbun::domain::types::NameserverListResponse`](#porkbundomaintypesnameserverlistresponse)
  * [`porkbun::domain::types::Label`](#porkbundomaintypeslabel)
  * [`porkbun::domain::types::DomainInfo`](#porkbundomaintypesdomaininfo)
  * [`porkbun::domain::types::DomainListResponse`](#porkbundomaintypesdomainlistresponse)
  * [`porkbun::domain::types::UrlForwardRecord`](#porkbundomaintypesurlforwardrecord)
  * [`porkbun::domain::types::UrlForwardListResponse`](#porkbundomaintypesurlforwardlistresponse)
  * [`porkbun::domain::types::PriceInfo`](#porkbundomaintypespriceinfo)
  * [`porkbun::domain::types::AdditionalPricing`](#porkbundomaintypesadditionalpricing)
  * [`porkbun::domain::types::DomainAvailability`](#porkbundomaintypesdomainavailability)
  * [`porkbun::domain::types::RateLimitInfo`](#porkbundomaintypesratelimitinfo)
  * [`porkbun::domain::types::DomainCheckResponse`](#porkbundomaintypesdomaincheckresponse)
  * [`porkbun::domain::types::GlueRecordIps`](#porkbundomaintypesgluerecordips)
  * [`porkbun::domain::types::GlueRecordListResponse`](#porkbundomaintypesgluerecordlistresponse)
  * [`porkbun::domain::types::RegisterOptions`](#porkbundomaintypesregisteroptions)
  * [`porkbun::domain::types::RenewOptions`](#porkbundomaintypesrenewoptions)
  * [`porkbun::domain::types::TransferOptions`](#porkbundomaintypestransferoptions)
  * [`porkbun::domain::types::DomainOrder`](#porkbundomaintypesdomainorder)
  * [`porkbun::domain::types::OrderPreview`](#porkbundomaintypesorderpreview)
  * [`porkbun::domain::types::TransferSetup`](#porkbundomaintypestransfersetup)
  * [`porkbun::domain::types::TransferPreparation`](#porkbundomaintypestransferpreparation)
  * [`porkbun::domain::types::TransferCancellation`](#porkbundomaintypestransfercancellation)
  * [`porkbun::domain::types::TransferAuthCodeUpdate`](#porkbundomaintypestransferauthcodeupdate)
  * [`porkbun::domain::types::Contact`](#porkbundomaintypescontact)
  * [`porkbun::domain::types::Contacts`](#porkbundomaintypescontacts)
  * [`porkbun::domain::types::UpdateContactsOptions`](#porkbundomaintypesupdatecontactsoptions)
  * [`porkbun::domain::types::UpdateContactsResponse`](#porkbundomaintypesupdatecontactsresponse)
  * [`porkbun::domains::types::ListDomainsOptions`](#porkbundomainstypeslistdomainsoptions)
  * [`porkbun::domains::types::BulkCheckResponse`](#porkbundomainstypesbulkcheckresponse)
  * [`porkbun::domains::types::AutoRenewResult`](#porkbundomainstypesautorenewresult)
  * [`porkbun::domains::types::AutoRenewResponse`](#porkbundomainstypesautorenewresponse)
  * [`porkbun::domains::types::Transfer`](#porkbundomainstypestransfer)
  * [`porkbun::domains::types::RegistrationRequirements`](#porkbundomainstypesregistrationrequirements)
  * [`porkbun::email::types::EmailForward`](#porkbunemailtypesemailforward)
  * [`porkbun::email::types::Usage`](#porkbunemailtypesusage)
  * [`porkbun::email::types::EmailForwardList`](#porkbunemailtypesemailforwardlist)
  * [`porkbun::email::types::EmailForwardOptions`](#porkbunemailtypesemailforwardoptions)
  * [`porkbun::email::types::RemovedMxRecord`](#porkbunemailtypesremovedmxrecord)
  * [`porkbun::email::types::EmailDnsChanges`](#porkbunemailtypesemaildnschanges)
  * [`porkbun::email::types::EmailForwardAdded`](#porkbunemailtypesemailforwardadded)
  * [`porkbun::email::types::EmailForwardDeleted`](#porkbunemailtypesemailforwarddeleted)
  * [`porkbun::email::types::Mailbox`](#porkbunemailtypesmailbox)
  * [`porkbun::email::types::RecurringPrice`](#porkbunemailtypesrecurringprice)
  * [`porkbun::email::types::MailboxList`](#porkbunemailtypesmailboxlist)
  * [`porkbun::email::types::MailboxSetupOptions`](#porkbunemailtypesmailboxsetupoptions)
  * [`porkbun::email::types::MailboxCreateOptions`](#porkbunemailtypesmailboxcreateoptions)
  * [`porkbun::email::types::MailboxRenewOptions`](#porkbunemailtypesmailboxrenewoptions)
  * [`porkbun::email::types::MailboxResponse`](#porkbunemailtypesmailboxresponse)
  * [`porkbun::email::types::MailboxRenewal`](#porkbunemailtypesmailboxrenewal)
  * [`porkbun::hosting::types::HostingCost`](#porkbunhostingtypeshostingcost)
  * [`porkbun::hosting::types::HostingPlan`](#porkbunhostingtypeshostingplan)
  * [`porkbun::hosting::types::HostingCreateOptions`](#porkbunhostingtypeshostingcreateoptions)
  * [`porkbun::hosting::types::PurchasedHosting`](#porkbunhostingtypespurchasedhosting)
  * [`porkbun::hosting::types::HostingPurchase`](#porkbunhostingtypeshostingpurchase)
  * [`porkbun::hosting::types::SiteSsl`](#porkbunhostingtypessitessl)
  * [`porkbun::hosting::types::SiteStorage`](#porkbunhostingtypessitestorage)
  * [`porkbun::hosting::types::SearchVisibility`](#porkbunhostingtypessearchvisibility)
  * [`porkbun::hosting::types::SiteOperation`](#porkbunhostingtypessiteoperation)
  * [`porkbun::hosting::types::StagingSummary`](#porkbunhostingtypesstagingsummary)
  * [`porkbun::hosting::types::WordPressSite`](#porkbunhostingtypeswordpresssite)
  * [`porkbun::hosting::types::WordPressHosting`](#porkbunhostingtypeswordpresshosting)
  * [`porkbun::hosting::types::HostingInfo`](#porkbunhostingtypeshostinginfo)
  * [`porkbun::hosting::types::HostingAutoRenew`](#porkbunhostingtypeshostingautorenew)
  * [`porkbun::hosting::types::DeployFile`](#porkbunhostingtypesdeployfile)
  * [`porkbun::hosting::types::SkippedFile`](#porkbunhostingtypesskippedfile)
  * [`porkbun::hosting::types::DeployResponse`](#porkbunhostingtypesdeployresponse)
  * [`porkbun::hosting::types::SiteFile`](#porkbunhostingtypessitefile)
  * [`porkbun::hosting::types::DeletedFile`](#porkbunhostingtypesdeletedfile)
  * [`porkbun::hosting::types::CreatedDir`](#porkbunhostingtypescreateddir)
  * [`porkbun::hosting::types::WpRequestOptions`](#porkbunhostingtypeswprequestoptions)
  * [`porkbun::hosting::types::WpResponse`](#porkbunhostingtypeswpresponse)
  * [`porkbun::hosting::types::WpMediaOptions`](#porkbunhostingtypeswpmediaoptions)
  * [`porkbun::hosting::types::WpMedia`](#porkbunhostingtypeswpmedia)
  * [`porkbun::hosting::types::WpMediaResponse`](#porkbunhostingtypeswpmediaresponse)
  * [`porkbun::hosting::types::WpCredentialOptions`](#porkbunhostingtypeswpcredentialoptions)
  * [`porkbun::hosting::types::WpCredentials`](#porkbunhostingtypeswpcredentials)
  * [`porkbun::hosting::types::WpCredentialInfo`](#porkbunhostingtypeswpcredentialinfo)
  * [`porkbun::hosting::types::WpRevokeOptions`](#porkbunhostingtypeswprevokeoptions)
  * [`porkbun::hosting::types::WpRevoked`](#porkbunhostingtypeswprevoked)
  * [`porkbun::hosting::types::SiteChange`](#porkbunhostingtypessitechange)
  * [`porkbun::hosting::types::BackupListOptions`](#porkbunhostingtypesbackuplistoptions)
  * [`porkbun::hosting::types::Backup`](#porkbunhostingtypesbackup)
  * [`porkbun::hosting::types::BackupList`](#porkbunhostingtypesbackuplist)
  * [`porkbun::hosting::types::BackupPair`](#porkbunhostingtypesbackuppair)
  * [`porkbun::hosting::types::StagingSource`](#porkbunhostingtypesstagingsource)
  * [`porkbun::hosting::types::PasswordProtection`](#porkbunhostingtypespasswordprotection)
  * [`porkbun::hosting::types::OutboundGuard`](#porkbunhostingtypesoutboundguard)
  * [`porkbun::hosting::types::StagingSite`](#porkbunhostingtypesstagingsite)
  * [`porkbun::hosting::types::StagingGateOptions`](#porkbunhostingtypesstaginggateoptions)
  * [`porkbun::hosting::types::StagingGuardOptions`](#porkbunhostingtypesstagingguardoptions)
  * [`porkbun::hosting::types::ManifestArtifact`](#porkbunhostingtypesmanifestartifact)
  * [`porkbun::hosting::types::ManifestOptions`](#porkbunhostingtypesmanifestoptions)
  * [`porkbun::hosting::types::ManifestSigning`](#porkbunhostingtypesmanifestsigning)
  * [`porkbun::hosting::types::UnsignedManifest`](#porkbunhostingtypesunsignedmanifest)
  * [`porkbun::hosting::types::ManifestPublishOptions`](#porkbunhostingtypesmanifestpublishoptions)
  * [`porkbun::hosting::types::PublishedManifest`](#porkbunhostingtypespublishedmanifest)
  * [`porkbun::link_in_bio::types::PagePlan`](#porkbunlink_in_biotypespageplan)
  * [`porkbun::link_in_bio::types::PageFeatures`](#porkbunlink_in_biotypespagefeatures)
  * [`porkbun::link_in_bio::types::PageProfile`](#porkbunlink_in_biotypespageprofile)
  * [`porkbun::link_in_bio::types::LinkProtection`](#porkbunlink_in_biotypeslinkprotection)
  * [`porkbun::link_in_bio::types::PageLink`](#porkbunlink_in_biotypespagelink)
  * [`porkbun::link_in_bio::types::PageSocials`](#porkbunlink_in_biotypespagesocials)
  * [`porkbun::link_in_bio::types::PageAppearance`](#porkbunlink_in_biotypespageappearance)
  * [`porkbun::link_in_bio::types::PageAnalytics`](#porkbunlink_in_biotypespageanalytics)
  * [`porkbun::link_in_bio::types::PageMailingList`](#porkbunlink_in_biotypespagemailinglist)
  * [`porkbun::link_in_bio::types::PageSettings`](#porkbunlink_in_biotypespagesettings)
  * [`porkbun::link_in_bio::types::LinkInBioPage`](#porkbunlink_in_biotypeslinkinbiopage)
  * [`porkbun::link_in_bio::types::LinkResponse`](#porkbunlink_in_biotypeslinkresponse)
  * [`porkbun::link_in_bio::types::ProfileOptions`](#porkbunlink_in_biotypesprofileoptions)
  * [`porkbun::link_in_bio::types::LinkProtectionOptions`](#porkbunlink_in_biotypeslinkprotectionoptions)
  * [`porkbun::link_in_bio::types::LinkOptions`](#porkbunlink_in_biotypeslinkoptions)
  * [`porkbun::link_in_bio::types::AppearanceOptions`](#porkbunlink_in_biotypesappearanceoptions)
  * [`porkbun::link_in_bio::types::PageSettingsOptions`](#porkbunlink_in_biotypespagesettingsoptions)
  * [`porkbun::market::types::ListingOptions`](#porkbunmarkettypeslistingoptions)
  * [`porkbun::market::types::Listing`](#porkbunmarkettypeslisting)
  * [`porkbun::market::types::ListingResponse`](#porkbunmarkettypeslistingresponse)
  * [`porkbun::market::types::AftermarketOptions`](#porkbunmarkettypesaftermarketoptions)
  * [`porkbun::market::types::AftermarketListing`](#porkbunmarkettypesaftermarketlisting)
  * [`porkbun::market::types::AftermarketResponse`](#porkbunmarkettypesaftermarketresponse)
  * [`porkbun::market::types::CloseoutOptions`](#porkbunmarkettypescloseoutoptions)
  * [`porkbun::market::types::Closeout`](#porkbunmarkettypescloseout)
  * [`porkbun::market::types::CloseoutResponse`](#porkbunmarkettypescloseoutresponse)
  * [`porkbun::market::types::CloseoutBuyOptions`](#porkbunmarkettypescloseoutbuyoptions)
  * [`porkbun::market::types::CloseoutPurchase`](#porkbunmarkettypescloseoutpurchase)
  * [`porkbun::mock::types::MockEndpoint`](#porkbunmocktypesmockendpoint)
  * [`porkbun::sandbox::types::SandboxTopup`](#porkbunsandboxtypessandboxtopup)
  * [`porkbun::sandbox::types::SandboxReset`](#porkbunsandboxtypessandboxreset)
  * [`porkbun::sandbox::types::SandboxWebhook`](#porkbunsandboxtypessandboxwebhook)
  * [`porkbun::ssl::types::SslBundleResponse`](#porkbunssltypessslbundleresponse)
  * [`porkbun::webhooks::types::WebhookEndpoint`](#porkbunwebhookstypeswebhookendpoint)
  * [`porkbun::webhooks::types::WebhookUpdateOptions`](#porkbunwebhookstypeswebhookupdateoptions)
  * [`porkbun::webhooks::types::WebhookTest`](#porkbunwebhookstypeswebhooktest)
  * [`porkbun::webhooks::types::DeliveryOptions`](#porkbunwebhookstypesdeliveryoptions)
  * [`porkbun::webhooks::types::WebhookDelivery`](#porkbunwebhookstypeswebhookdelivery)
  * [`porkbun::webhooks::types::DeliveryListResponse`](#porkbunwebhookstypesdeliverylistresponse)
* [4. Name.com Client](#4-namecom-client)
  * [`name_com::NameDotCom`](#name_comnamedotcom)
* [5. Name.com Sub-Clients](#5-namecom-sub-clients)
  * [`name_com::account::AccountClient`](#name_comaccountaccountclient)
  * [`name_com::contact_verification::ContactVerificationClient`](#name_comcontact_verificationcontactverificationclient)
  * [`name_com::dns::DnsClient`](#name_comdnsdnsclient)
  * [`name_com::domain::DomainsClient`](#name_comdomaindomainsclient)
  * [`name_com::domain::DomainClient`](#name_comdomaindomainclient)
  * [`name_com::domain_info::DomainInfoClient`](#name_comdomain_infodomaininfoclient)
  * [`name_com::email_forwarding::EmailForwardingClient`](#name_comemail_forwardingemailforwardingclient)
  * [`name_com::notifications::NotificationsClient`](#name_comnotificationsnotificationsclient)
  * [`name_com::orders::OrdersClient`](#name_comordersordersclient)
  * [`name_com::pricing::PricingClient`](#name_compricingpricingclient)
  * [`name_com::transfers::TransfersClient`](#name_comtransferstransfersclient)
  * [`name_com::url_forwarding::UrlForwardingClient`](#name_comurl_forwardingurlforwardingclient)
  * [`name_com::vanity_ns::VanityNameserverClient`](#name_comvanity_nsvanitynameserverclient)
* [6. Name.com Types](#6-namecom-types)
  * [`name_com::types::Hello`](#name_comtypeshello)
  * [`name_com::types::Contact`](#name_comtypescontact)
  * [`name_com::types::Contacts`](#name_comtypescontacts)
  * [`name_com::account::types::CreateAccountPayload`](#name_comaccounttypescreateaccountpayload)
  * [`name_com::account::types::CreateAccountResponse`](#name_comaccounttypescreateaccountresponse)
  * [`name_com::contact_verification::types::UnverifiedContact`](#name_comcontact_verificationtypesunverifiedcontact)
  * [`name_com::contact_verification::types::ContactVerificationResend`](#name_comcontact_verificationtypescontactverificationresend)
  * [`name_com::dns::types::DnsRecord`](#name_comdnstypesdnsrecord)
  * [`name_com::dns::types::DnsRecordPayload`](#name_comdnstypesdnsrecordpayload)
  * [`name_com::dns::types::DnssecRecord`](#name_comdnstypesdnssecrecord)
  * [`name_com::dns::types::DnssecCreatePayload`](#name_comdnstypesdnsseccreatepayload)
  * [`name_com::domain::types::Domain`](#name_comdomaintypesdomain)
  * [`name_com::domain::types::ListDomainsOptions`](#name_comdomaintypeslistdomainsoptions)
  * [`name_com::domain::types::DomainCreatePayload`](#name_comdomaintypesdomaincreatepayload)
  * [`name_com::domain::types::DomainClaimsAcceptance`](#name_comdomaintypesdomainclaimsacceptance)
  * [`name_com::domain::types::CreateDomainRequest`](#name_comdomaintypescreatedomainrequest)
  * [`name_com::domain::types::CreateDomainResponse`](#name_comdomaintypescreatedomainresponse)
  * [`name_com::domain::types::UpdateDomainPayload`](#name_comdomaintypesupdatedomainpayload)
  * [`name_com::domain::types::GetAuthCodeResponse`](#name_comdomaintypesgetauthcoderesponse)
  * [`name_com::domain::types::AvailabilityResult`](#name_comdomaintypesavailabilityresult)
  * [`name_com::domain::types::CheckAvailabilityResponse`](#name_comdomaintypescheckavailabilityresponse)
  * [`name_com::domain::types::SearchPayload`](#name_comdomaintypessearchpayload)
  * [`name_com::domain::types::ZoneCheckResult`](#name_comdomaintypeszonecheckresult)
  * [`name_com::domain::types::ZoneCheckResponse`](#name_comdomaintypeszonecheckresponse)
  * [`name_com::domain::types::DomainPricing`](#name_comdomaintypesdomainpricing)
  * [`name_com::domain::types::PurchasePayload`](#name_comdomaintypespurchasepayload)
  * [`name_com::domain::types::PurchaseResponse`](#name_comdomaintypespurchaseresponse)
  * [`name_com::domain_info::types::TldInfo`](#name_comdomain_infotypestldinfo)
  * [`name_com::domain_info::types::Required`](#name_comdomain_infotypesrequired)
  * [`name_com::domain_info::types::RequirementFieldOption`](#name_comdomain_infotypesrequirementfieldoption)
  * [`name_com::domain_info::types::RequirementOptions`](#name_comdomain_infotypesrequirementoptions)
  * [`name_com::domain_info::types::RequirementField`](#name_comdomain_infotypesrequirementfield)
  * [`name_com::domain_info::types::RequirementGroup`](#name_comdomain_infotypesrequirementgroup)
  * [`name_com::domain_info::types::TldRequirements`](#name_comdomain_infotypestldrequirements)
  * [`name_com::domain_info::types::TrademarkClaim`](#name_comdomain_infotypestrademarkclaim)
  * [`name_com::domain_info::types::DomainClaims`](#name_comdomain_infotypesdomainclaims)
  * [`name_com::email_forwarding::types::EmailForwarding`](#name_comemail_forwardingtypesemailforwarding)
  * [`name_com::notifications::types::Subscription`](#name_comnotificationstypessubscription)
  * [`name_com::notifications::types::SubscriptionUpdatePayload`](#name_comnotificationstypessubscriptionupdatepayload)
  * [`name_com::notifications::types::WebhookPayload`](#name_comnotificationstypeswebhookpayload)
  * [`name_com::notifications::types::WebhookEvent`](#name_comnotificationstypeswebhookevent)
  * [`name_com::notifications::types::ContactVerificationStatus`](#name_comnotificationstypescontactverificationstatus)
  * [`name_com::notifications::types::RegistryComplianceNotice`](#name_comnotificationstypesregistrycompliancenotice)
  * [`name_com::orders::types::ListOrdersOptions`](#name_comorderstypeslistordersoptions)
  * [`name_com::orders::types::OrderItem`](#name_comorderstypesorderitem)
  * [`name_com::orders::types::Order`](#name_comorderstypesorder)
  * [`name_com::orders::types::RefundItemResult`](#name_comorderstypesrefunditemresult)
  * [`name_com::orders::types::RefundResponse`](#name_comorderstypesrefundresponse)
  * [`name_com::pricing::types::TldPrice`](#name_compricingtypestldprice)
  * [`name_com::pricing::types::PremiumDomainsDownload`](#name_compricingtypespremiumdomainsdownload)
  * [`name_com::transfers::types::Transfer`](#name_comtransferstypestransfer)
  * [`name_com::transfers::types::CreateTransferPayload`](#name_comtransferstypescreatetransferpayload)
  * [`name_com::transfers::types::TransferWarnings`](#name_comtransferstypestransferwarnings)
  * [`name_com::transfers::types::CreateTransferResponse`](#name_comtransferstypescreatetransferresponse)
  * [`name_com::transfers::types::CancelTransferOutResponse`](#name_comtransferstypescanceltransferoutresponse)
  * [`name_com::transfers::types::InternalTransferPayload`](#name_comtransferstypesinternaltransferpayload)
  * [`name_com::transfers::types::TransferEligibility`](#name_comtransferstypestransfereligibility)
  * [`name_com::url_forwarding::types::UrlForwardingRecord`](#name_comurl_forwardingtypesurlforwardingrecord)
  * [`name_com::url_forwarding::types::UrlForwardingCreatePayload`](#name_comurl_forwardingtypesurlforwardingcreatepayload)
  * [`name_com::url_forwarding::types::UrlForwardingUpdatePayload`](#name_comurl_forwardingtypesurlforwardingupdatepayload)
  * [`name_com::url_forwarding::types::UrlForwardingPatchPayload`](#name_comurl_forwardingtypesurlforwardingpatchpayload)
  * [`name_com::vanity_ns::types::VanityNameserver`](#name_comvanity_nstypesvanitynameserver)
  * [`name_com::vanity_ns::types::VanityNsCreatePayload`](#name_comvanity_nstypesvanitynscreatepayload)
  * [`name_com::vanity_ns::types::VanityNsUpdatePayload`](#name_comvanity_nstypesvanitynsupdatepayload)
* [7. Error Handling](#7-error-handling)
  * [`registrar::Result`](#registrarresult)
  * [`registrar::Error`](#registrarerror)
  * [`registrar::ApiError`](#registrarapierror)

## 1. Porkbun Client

Requires the `porkbun` feature, which is on by default.

### `porkbun::Porkbun`

The client for the Porkbun v3 API. It holds the credentials and an HTTP client. `Debug` hides both keys.

* `pub fn new(apikey: String, secretapikey: String) -> Self`: Creates a new Porkbun client for the production API.
  * `apikey` - Your Porkbun API key.
  * `secretapikey` - Your Porkbun Secret API key.
* `pub fn with_base_url(base_url: String, apikey: String, secretapikey: String) -> Self`: Creates a client for another API address, such as a test server.
* `pub async fn ping(&self) -> Result<PingResponse>`: Pings the Porkbun API to test credentials. A successful `Ok(...)` response confirms that your authentication details are correct. The response includes your public IP address as seen by the Porkbun servers.
* `pub async fn get_pricing(&self) -> Result<PricingResponse>`: Retrieves the pricing for all supported Top-Level Domains (TLDs). This endpoint does not require authentication.
* `pub async fn get_pricing_for(&self, tlds: &[&str]) -> Result<PricingResponse>`: Retrieves the pricing for the given TLDs. This endpoint does not require authentication.
* `pub async fn ip(&self) -> Result<IpResponse>`: Retrieves your public IP address without checking the credentials.
* `pub fn domain<'a>(&'a self, domain: &'a str) -> Domain<'a>`: Returns a client for performing domain-specific actions like managing nameservers, URL forwarding and glue records.
  * `domain` - The domain name to operate on (e.g., "example.com").
* `pub fn dns<'a>(&'a self, domain: &'a str) -> Dns<'a>`: Returns a client for performing DNS and DNSSEC record management.
  * `domain` - The domain name whose DNS records you want to manage.
* `pub fn ssl<'a>(&'a self, domain: &'a str) -> Ssl<'a>`: Returns a client for SSL-related actions, specifically for retrieving certificate bundles.
  * `domain` - The domain name whose SSL bundle you want to retrieve.
* `pub fn domains(&self) -> Domains<'_>`: Access functionality that covers more than one domain.
* `pub fn email<'a>(&'a self, domain: &'a str) -> Email<'a>`: Access email forwards and mailboxes.
  * `domain` - The domain name whose email you want to manage.
* `pub fn account(&self) -> Account<'_>`: Access the balance, funding, invoices and verification of the account.
* `pub fn api_keys(&self) -> ApiKeys<'_>`: Access API key authorization, sharing and revoking.
* `pub fn market(&self) -> Market<'_>`: Access domains for sale.
* `pub fn webhooks(&self) -> Webhooks<'_>`: Access outbound webhooks.
* `pub fn sandbox(&self) -> Sandbox<'_>`: Access the sandbox account.
* `pub fn hosting<'a>(&'a self, domain: &'a str) -> Hosting<'a>`: Access the hosting of a domain.
  * `domain` - The domain name whose hosting you want to manage.
* `pub async fn hosting_plans(&self) -> Result<Vec<HostingPlan>>`: Retrieves the plans `Hosting::create` sells.
* `pub fn cloudflare(&self) -> Cloudflare<'_>`: Access moves to Cloudflare and the zones there.
* `pub fn link_in_bio<'a>(&'a self, domain: &'a str) -> LinkInBio<'a>`: Access the Link in Bio page of a domain.
  * `domain` - The domain name whose page you want to manage.
* `pub fn agents(&self) -> Agents<'_>`: Access AI agent names (ANS).
* `pub fn mock(&self) -> Mock<'_>`: Access the mock server.
* `pub fn with_timeout(&self, timeout: Duration) -> Self`: Returns a client that gives up on a call after `timeout`, response included. The default is 2 minutes. A write that times out may still have been carried out.
* `pub fn with_idempotency_key(&self, key: impl Into<String>) -> Self`: Returns a client that sends `key` with every write. Repeating a write with the same key within 24 hours returns the first response instead of doing it again. Use a new key for each write: the API rejects a key it has seen with a different body.
* `pub async fn dry_run<T, F, Fut>(&self, call: F) -> Result<DryRunPreview> where F: FnOnce(Self) -> Fut, Fut: Future<Output = Result<T>>`: Asks what a write would do without doing it. `call` gets a client whose first write is sent as a dry run. Use only that client inside `call`. A write that has no dry run is not sent and gives `Error::NoDryRun`.

## 2. Porkbun Sub-Clients

### `porkbun::account::Account`

Provides access to the account itself. Amounts are in US cents. Created via `Porkbun::account()`.

* `pub async fn balance(&self) -> Result<Balance>`: Retrieves the account credit balance.
* `pub async fn api_settings(&self) -> Result<ApiSettingsResponse>`: Retrieves the spend limits and top-up settings of the API.
* `pub async fn auto_topup(&self) -> Result<AutoTopup>`: Retrieves the automatic top-up settings.
* `pub async fn set_auto_topup(&self, options: &AutoTopupOptions) -> Result<AutoTopup>`: Changes the automatic top-up settings.
* `pub async fn topup(&self, options: &TopupOptions) -> Result<TopupResponse>`: Charges the card on file and adds the amount to the balance.
* `pub async fn topup_crypto(&self, options: &TopupOptions) -> Result<CryptoTopup>`: Starts a cryptocurrency payment that adds to the balance.
* `pub async fn topup_crypto_status(&self, checkout_id: &str) -> Result<CryptoTopupStatus>`: Retrieves the state of a cryptocurrency payment.
* `pub async fn topup_mpp(&self, options: &TopupOptions) -> Result<MppTopup>`: Starts a Machine Payments Protocol payment that adds to the balance.
* `pub async fn invoices(&self, options: &ListInvoicesOptions) -> Result<InvoiceListResponse>`: Retrieves one page of invoices.
* `pub async fn invoice(&self, order_id: i64) -> Result<Invoice>`: Retrieves an invoice.
* `pub async fn invoice_pdf(&self, order_id: i64) -> Result<InvoicePdf>`: Retrieves an invoice as a base64-encoded PDF.
* `pub async fn invite(&self, options: &InviteOptions<'_>) -> Result<Invite>`: Creates a link that invites a person to open an account.
* `pub async fn invite_status(&self, token: &str) -> Result<InviteStatus>`: Retrieves the state of an invite.
* `pub async fn send_phone_code(&self, channel: Option<&str>) -> Result<VerificationCode>`: Sends a code to the account's phone.
  * `channel` - "sms" or "call".
* `pub async fn confirm_phone(&self, code: &str) -> Result<VerificationResult>`: Confirms the account's phone with the code it received.
* `pub async fn send_email_code(&self) -> Result<VerificationCode>`: Sends a code to the account's email address.
* `pub async fn confirm_email(&self, code: &str) -> Result<VerificationResult>`: Confirms the account's email address with the code it received.

### `porkbun::agents::Agents`

Provides access to agent names. Created via `Porkbun::agents()`.

* `pub async fn register(&self, options: &AgentRegistration<'_>) -> Result<AgentProgress>`: Registers an agent. The registration is public and permanent.
* `pub async fn advance(&self, agent_id: &str) -> Result<AgentProgress>`: Runs one round of validation. Repeat it until `agent_status` is "ACTIVE".
* `pub async fn list(&self) -> Result<Vec<Agent>>`: Retrieves every agent of the account, newest first.
* `pub async fn get(&self, agent_id: &str) -> Result<Agent>`: Retrieves one agent.
* `pub async fn check(&self, agent_id: &str) -> Result<AgentCheck>`: Checks one agent from public data.
* `pub async fn revoke(&self, agent_id: &str, options: &AgentRevocation<'_>) -> Result<AgentRevoked>`: Revokes an agent. The revocation is public and permanent.
* `pub async fn enable_dnssec(&self, agent_id: &str) -> Result<AgentDnssec>`: Turns on DNSSEC for the agent's domain.
* `pub async fn search(&self, options: &AgentSearchOptions<'_>) -> Result<AgentSearchResponse>`: Searches the public directory of agents.
* `pub async fn rotate_identity(&self, agent_id: &str, identity_csr_pem: &str) -> Result<AgentCertificates>`: Issues a certificate for a new identity key. The agent keeps its name.
  * `identity_csr_pem` - The certificate request for the new key.
* `pub async fn certificates(&self, agent_id: &str) -> Result<AgentCertificates>`: Retrieves the agent's identity certificates.
* `pub async fn verify_host(&self, host: &str, version: Option<&str>) -> Result<HostCheck>`: Checks the agent of any host from public data. This endpoint does not use the client's keys.
* `pub async fn verify_manifest(&self, url: &str, check_artifacts: bool, fresh: bool) -> Result<ManifestCheck>`: Checks that the agent a manifest names signed it. This endpoint does not use the client's keys.
  * `check_artifacts` - Also compares the files the manifest lists.
  * `fresh` - Ignores a cached result.
* `pub async fn verify_artifact(&self, url: &str, fresh: bool) -> Result<ArtifactProvenance>`: Checks which agent published a file. This endpoint does not use the client's keys.
  * `fresh` - Ignores a cached result.

### `porkbun::api_keys::ApiKeys`

Provides access to API key management. Created via `Porkbun::api_keys()`.

* `pub async fn request(&self, options: &ApiKeyRequestOptions<'_>) -> Result<ApiKeyRequest>`: Asks a Porkbun user to grant this app an API key. Send the user to `auth_url`, then call `retrieve`. This endpoint does not use the client's keys.
* `pub async fn retrieve(&self, request_token: &str, code_verifier: Option<&str>) -> Result<ApiKeyGrant>`: Fetches the key of a granted request. `status` is "PENDING" until the user approves. This endpoint does not use the client's keys.
* `pub async fn claim(&self, share_token: &str) -> Result<ApiKeyClaim>`: Exchanges a share token for the key it grants. This endpoint does not use the client's keys.
* `pub async fn revoke(&self) -> Result<ApiKeyRevocation>`: Revokes the client's own API key. The client cannot make authenticated calls afterwards.
* `pub async fn share(&self, options: &ApiKeyShareOptions<'_>) -> Result<ApiKeyShareResponse>`: Offers another person access to one domain.
* `pub async fn shares(&self) -> Result<Vec<ApiKeyShare>>`: Retrieves every share made with this account.
* `pub async fn revoke_share(&self, id: i64) -> Result<StatusResponse>`: Withdraws a share.

### `porkbun::cloudflare::Cloudflare`

Provides access to Cloudflare. Responses are raw JSON because Porkbun does not document their fields. Created via `Porkbun::cloudflare()`.

* `pub async fn connection(&self) -> Result<Value>`: Retrieves the state of the connection. When `connected` is false, the account holder opens `connectUrl` in a browser.
* `pub async fn inventory(&self) -> Result<Value>`: Retrieves every domain and whether it can move.
* `pub async fn queue(&self) -> Result<Value>`: Retrieves every move the account has asked for.
* `pub async fn connect(&self, domains: &[&str]) -> Result<Value>`: Queues domains to move. Follow them with `queue` or `status`.
* `pub async fn disconnect(&self) -> Result<Value>`: Removes the stored connection. Domains that have moved stay at Cloudflare.
* `pub async fn status(&self, domain: &str) -> Result<Value>`: Retrieves the move of one domain.
* `pub async fn preview(&self, domain: &str) -> Result<Value>`: Retrieves the DNS records a move would copy and drop.
* `pub async fn retry(&self, domain: &str) -> Result<Value>`: Queues a failed or skipped domain again.
* `pub async fn rollback(&self, domain: &str) -> Result<Value>`: Points a moved domain back at Porkbun's nameservers. The Cloudflare zone stays.
* `pub async fn set_proxy(&self, domain: &str, enabled: bool, records: Option<&[&str]>) -> Result<Value>`: Turns the Cloudflare proxy on or off.
  * `records` - The names to change, with "@" for the domain itself. `None` changes every record that can be proxied.
* `pub async fn zone(&self, domain: &str) -> Result<Value>`: Retrieves the state of the zone at Cloudflare.
* `pub async fn zone_settings(&self, domain: &str) -> Result<Value>`: Retrieves the zone settings `set_zone_settings` can change.
* `pub async fn set_zone_settings(&self, domain: &str, options: &ZoneSettingsOptions<'_>) -> Result<Value>`: Changes zone settings.
* `pub async fn records(&self, domain: &str) -> Result<Value>`: Retrieves the DNS records of the zone.
* `pub async fn create_record(&self, domain: &str, options: &CloudflareRecordOptions<'_>) -> Result<Value>`: Creates a DNS record in the zone. `options.type` is required.
* `pub async fn edit_record(&self, domain: &str, record_id: &str, options: &CloudflareRecordOptions<'_>) -> Result<Value>`: Changes a DNS record in the zone. Unset fields keep their value.
* `pub async fn delete_record(&self, domain: &str, record_id: &str) -> Result<Value>`: Deletes a DNS record from the zone.

### `porkbun::dns::Dns`

Provides access to the DNS functionality of the Porkbun API. Created via `Porkbun::dns("example.com")`.

* `pub async fn create_record(&self, options: DnsRecordCreateOptions<'_>) -> Result<DnsRecordCreateResponse>`: Creates a new DNS record. The details are specified in the `options` payload.
  * `options` - A struct containing all configuration for the new record.
* `pub async fn edit_record_by_id(&self, record_id: u64, options: DnsRecordEditOptions<'_>) -> Result<StatusResponse>`: Edits a specific DNS record by its ID. Only the fields set in the `options` payload will be changed.
  * `record_id` - The numeric ID of the DNS record to edit.
  * `options` - A struct containing the fields to change.
* `pub async fn delete_record_by_id(&self, record_id: u64) -> Result<StatusResponse>`: Deletes a specific DNS record by its numeric ID.
  * `record_id` - The numeric ID of the record to delete.
* `pub async fn retrieve_all_records(&self) -> Result<Vec<DnsRecord>>`: Retrieves all DNS records for the domain.
* `pub async fn retrieve_record_by_id(&self, record_id: u64) -> Result<Option<DnsRecord>>`: Retrieves a single DNS record by its ID. Returns `Ok(None)` if no record with that ID is found.
  * `record_id` - The numeric ID of the record to retrieve.
* `pub async fn retrieve_records_by_name_type(&self, record_type: &str, subdomain: &str) -> Result<Vec<DnsRecord>>`: Retrieves all records that match a given name and type. Use an empty string for `subdomain` to match the root domain.
  * `record_type` - The type of records to retrieve (e.g., "A", "CNAME").
  * `subdomain` - The subdomain to match. Use an empty string for the root domain.
* `pub async fn create_dnssec_record(&self, record: &'a DnssecRecord) -> Result<StatusResponse>`: Creates a new DNSSEC record at the registry.
  * `record` - A reference to a `DnssecRecord` struct with the new record's data.
* `pub async fn get_dnssec_records(&self) -> Result<std::collections::HashMap<String, DnssecRecord>>`: Retrieves all DNSSEC records for the domain from the registry.
* `pub async fn delete_dnssec_record(&self, key_tag: &str) -> Result<StatusResponse>`: Deletes a DNSSEC record from the registry by its key tag.
  * `key_tag` - The key tag of the record to delete.
* `pub async fn edit_records_by_name_type(&self, record_type: &str, subdomain: &str, options: &types::DnsRecordBulkEditOptions<'_>) -> Result<StatusResponse>`: Edits every record of one type and subdomain.
  * `subdomain` - The host part or `""` for the domain itself.
* `pub async fn delete_records_by_name_type(&self, record_type: &str, subdomain: &str) -> Result<StatusResponse>`: Deletes every record of one type and subdomain.
  * `subdomain` - The host part or `""` for the domain itself.
* `pub async fn preflight(&self, intent: Option<&str>) -> Result<types::DnsPreflight>`: Checks whether a DNS change is safe to make.
  * `intent` - "general", "move-nameservers", "transfer-out" or "enable-dnssec".
* `pub async fn history(&self) -> Result<Vec<types::RestorePoint>>`: Retrieves the saved states of the zone.
* `pub async fn diff(&self, snapshot_id: i64) -> Result<types::DnsDiff>`: Compares the zone with a saved state.
* `pub async fn restore(&self, options: &types::DnsRestoreOptions) -> Result<types::DnsRestoreResponse>`: Restores a saved state of the zone.
* `pub async fn scan(&self) -> Result<Vec<types::ZoneRecord>>`: Looks up the records the domain publishes now. It cannot find every record.
* `pub async fn import(&self, records: Option<&[types::ZoneRecord]>) -> Result<types::DnsImportResponse>`: Adds at most 500 records to the zone or the ones `scan` finds when `records` is `None`. Records the zone already has are skipped.

### `porkbun::domain::Domain`

Provides access to the Domain functionality of the Porkbun API. Created via `Porkbun::domain("example.com")`.

* `pub async fn update_nameservers(&self, nameservers: &[&str]) -> Result<StatusResponse>`: Updates the authoritative nameservers for the domain.
  * `nameservers` - A slice of nameserver hostnames (e.g., `&["ns1.example.com"]`).
* `pub async fn get_nameservers(&self) -> Result<NameserverListResponse>`: Retrieves the current authoritative nameservers for the domain.
* `pub async fn list_all(&self, include_labels: bool) -> Result<Vec<DomainInfo>>`: Retrieves all domains in your account. This method handles pagination internally to return a complete list.
  * `include_labels` - If true, includes any labels assigned to domains.
* `pub async fn add_url_forward(&self, options: &UrlForwardRecord) -> Result<StatusResponse>`: Adds a URL forwarding record for the domain.
  * `options` - A reference to a `UrlForwardRecord` containing all configuration.
* `pub async fn get_url_forwarding(&self) -> Result<Vec<UrlForwardRecord>>`: Retrieves all URL forwarding records for the domain.
* `pub async fn delete_url_forward(&self, record_id: u64) -> Result<StatusResponse>`: Deletes a specific URL forwarding record by its numeric ID.
  * `record_id` - The numeric ID of the URL forward record to delete.
* `pub async fn check(&self) -> Result<DomainCheckResponse>`: Checks the availability of the domain.
* `pub async fn create_glue_record(&self, subdomain: &str, ips: &[IpAddr]) -> Result<StatusResponse>`: Creates a glue record for a subdomain of the current domain.
  * `subdomain` - The host part of the glue record (e.g., "ns1").
  * `ips` - A slice of IP addresses (v4 or v6) for the glue record.
* `pub async fn update_glue_record(&self, subdomain: &str, ips: &[IpAddr]) -> Result<StatusResponse>`: Updates an existing glue record, replacing its IP addresses.
  * `subdomain` - The host part of the glue record to update.
  * `ips` - The new slice of IP addresses for the glue record.
* `pub async fn delete_glue_record(&self, subdomain: &str) -> Result<StatusResponse>`: Deletes a glue record.
  * `subdomain` - The host part of the glue record to delete.
* `pub async fn get_glue_records(&self) -> Result<Vec<(String, GlueRecordIps)>>`: Retrieves all glue records for the domain.
* `pub async fn get(&self) -> Result<DomainInfo>`: Retrieves the details of the domain.
* `pub async fn register(&self, options: &RegisterOptions<'_>) -> Result<DomainOrder>`: Registers the domain. This agrees to Porkbun's terms and spends money.
* `pub async fn preview_register(&self, options: &RegisterOptions<'_>) -> Result<OrderPreview>`: Checks what `register` would do and cost, without registering the domain.
* `pub async fn renew(&self, options: &RenewOptions<'_>) -> Result<DomainOrder>`: Renews the domain. This spends money.
* `pub async fn preview_renew(&self, options: &RenewOptions<'_>) -> Result<OrderPreview>`: Checks what `renew` would do and cost, without renewing the domain.
* `pub async fn transfer(&self, options: &TransferOptions<'_>) -> Result<DomainOrder>`: Transfers the domain in from another registrar. This spends money.
* `pub async fn preview_transfer(&self, options: &TransferOptions<'_>) -> Result<OrderPreview>`: Checks what `transfer` would do and cost, without starting a transfer.
* `pub async fn transfer_status(&self) -> Result<Transfer>`: Retrieves the state of the domain's transfer.
* `pub async fn transfer_setup(&self) -> Result<TransferSetup>`: Retrieves the DNS setup of a held transfer.
* `pub async fn prepare_transfer(&self) -> Result<TransferPreparation>`: Creates an empty DNS zone for a held transfer. Fill it with `Dns::import`, then call `start_transfer`.
* `pub async fn start_transfer(&self, force: bool) -> Result<StatusResponse>`: Starts a held transfer.
  * `force` - Starts even when the zone has no records, which leaves the domain without DNS.
* `pub async fn cancel_transfer(&self) -> Result<TransferCancellation>`: Cancels the domain's transfer.
* `pub async fn update_transfer_auth_code(&self, auth_code: &str) -> Result<TransferAuthCodeUpdate>`: Replaces the auth code of the domain's transfer.
* `pub async fn set_auto_renew(&self, on: bool) -> Result<AutoRenewResponse>`: Turns automatic renewal on or off.
* `pub async fn contacts(&self) -> Result<Contacts>`: Retrieves the domain's contacts.
* `pub async fn update_contacts(&self, options: &UpdateContactsOptions<'_>) -> Result<UpdateContactsResponse>`: Changes the domain's contacts.

### `porkbun::domains::Domains`

Provides access to calls that cover more than one domain. Created via `Porkbun::domains()`.

* `pub async fn list(&self, options: &ListDomainsOptions<'_>) -> Result<Vec<DomainInfo>>`: Retrieves every domain that matches `options`. This method handles pagination internally, from `options.start` on.
* `pub async fn check(&self, domains: &[&str]) -> Result<BulkCheckResponse>`: Checks the availability of several domains in one call.
* `pub async fn set_auto_renew(&self, domains: &[&str], on: bool) -> Result<AutoRenewResponse>`: Turns automatic renewal on or off for several domains.
* `pub async fn transfers(&self) -> Result<Vec<Transfer>>`: Retrieves the active transfers into the account. Completed and canceled ones are left out.
* `pub async fn registration_requirements(&self, tld: &str) -> Result<RegistrationRequirements>`: Retrieves what a TLD requires to register a domain.

### `porkbun::email::Email`

Provides access to email for a specific domain. Created via `Porkbun::email("example.com")`.

* `pub async fn forwards(&self) -> Result<EmailForwardList>`: Retrieves the email forwards of the domain.
* `pub async fn add_forward(&self, options: &EmailForwardOptions<'_>) -> Result<EmailForwardAdded>`: Adds an email forward. It may replace the domain's MX records.
* `pub async fn delete_forward(&self, address: &str, forward_to: &str) -> Result<EmailForwardDeleted>`: Deletes an email forward.
* `pub async fn mailboxes(&self) -> Result<MailboxList>`: Retrieves the mailboxes of the domain.
* `pub async fn setup_mailbox(&self, options: &MailboxSetupOptions<'_>) -> Result<MailboxResponse>`: Sets up a mailbox that has already been paid for.
* `pub async fn create_mailbox(&self, options: &MailboxCreateOptions<'_>) -> Result<MailboxResponse>`: Buys a mailbox and sets it up. This agrees to Porkbun's terms.
* `pub async fn renew_mailbox(&self, options: &MailboxRenewOptions<'_>) -> Result<MailboxRenewal>`: Renews a mailbox. This agrees to Porkbun's terms.
* `pub async fn set_password(&self, email_address: &str, password: &str) -> Result<StatusResponse>`: Changes a mailbox password. `email_address` is the full address.

### `porkbun::hosting::Hosting`

Provides access to the hosting of a specific domain. Created via `Porkbun::hosting("example.com")`.

* `pub async fn get(&self) -> Result<Option<HostingInfo>>`: Retrieves the hosting of the domain or `None` when it has none.
* `pub async fn create(&self, options: &HostingCreateOptions<'_>) -> Result<HostingPurchase>`: Buys a plan. This agrees to Porkbun's terms. A domain's first plan of a product starts as a free trial that renews at the plan price.
* `pub async fn cancel(&self) -> Result<StatusResponse>`: Cancels the plan now and takes the site down.
* `pub async fn set_auto_renew(&self, on: bool) -> Result<HostingAutoRenew>`: Turns automatic renewal on or off.
* `pub async fn deploy(&self, files: &[DeployFile<'_>]) -> Result<DeployResponse>`: Uploads files to a static site, at most 10 MB in one call.
* `pub async fn files(&self, path: Option<&str>) -> Result<Vec<String>>`: Retrieves the names in a directory of a static site.
  * `path` - The directory or `None` for the top one.
* `pub async fn read_files(&self, paths: &[&str]) -> Result<Vec<SiteFile>>`: Reads at most 20 files of a static site.
* `pub async fn delete_file(&self, path: &str, recursive: bool) -> Result<DeletedFile>`: Deletes a file or directory of a static site.
  * `recursive` - Also deletes the files in a directory.
* `pub async fn make_dir(&self, path: &str) -> Result<CreatedDir>`: Creates a directory in a static site.
* `pub async fn wp_request(&self, options: &WpRequestOptions<'_>) -> Result<WpResponse>`: Calls the site's WordPress REST API.
* `pub async fn wp_upload_media(&self, options: &WpMediaOptions<'_>) -> Result<WpMediaResponse>`: Adds a file to the WordPress media library, at most about 10 MB.
* `pub async fn create_wp_credentials(&self, options: &WpCredentialOptions<'_>) -> Result<WpCredentials>`: Creates a WordPress application password.
* `pub async fn wp_credentials(&self, wp_user: Option<&str>) -> Result<Vec<WpCredentialInfo>>`: Retrieves the application passwords of the site, without the passwords themselves.
  * `wp_user` - One WordPress user. `None` covers `porkbun-agent` and every administrator.
* `pub async fn delete_wp_credentials(&self, options: &WpRevokeOptions<'_>) -> Result<WpRevoked>`: Revokes WordPress application passwords.
* `pub async fn set_php_version(&self, version: &str) -> Result<SiteChange>`: Sets the PHP version to one of `WordPressSite::available_php_versions`.
* `pub async fn set_wordpress_version(&self, version: &str) -> Result<SiteChange>`: Sets the WordPress version.
  * `version` - "latest" or "previous".
* `pub async fn reissue_ssl(&self) -> Result<SiteChange>`: Restarts issuing the WordPress site's certificate.
* `pub async fn set_search_visibility(&self, visible: bool) -> Result<SiteChange>`: Allows search engines to index the WordPress site or asks them not to.
* `pub async fn backups(&self, options: &BackupListOptions<'_>) -> Result<BackupList>`: Retrieves the backups.
* `pub async fn create_backup(&self, staging: bool) -> Result<SiteChange>`: Starts a backup of the files and the database. Only one such backup of each type can exist.
  * `staging` - Uses the staging site instead of the live one.
* `pub async fn delete_backup(&self, id: &str, staging: bool) -> Result<SiteChange>`: Deletes a backup made with `create_backup`.
  * `staging` - Uses the staging site instead of the live one.
* `pub async fn restore_backup(&self, backups: &BackupPair<'_>, staging: bool) -> Result<SiteChange>`: Replaces the site's files and database with a backup. Later changes are lost.
  * `staging` - Uses the staging site instead of the live one.
* `pub async fn staging(&self) -> Result<Option<StagingSite>>`: Retrieves the staging site or `None` when there is none.
* `pub async fn create_staging(&self, backups: Option<&BackupPair<'_>>) -> Result<Option<StagingSite>>`: Creates a staging site, from the live site when `backups` is `None`. Follow it with `staging`.
* `pub async fn reset_staging(&self, backups: Option<&BackupPair<'_>>) -> Result<SiteChange>`: Replaces the staging site, from the live site when `backups` is `None`. Changes made on it are lost.
* `pub async fn publish_staging(&self) -> Result<SiteChange>`: Replaces the live site's files and database with the staging site's.
* `pub async fn delete_staging(&self) -> Result<SiteChange>`: Deletes the staging site and its backups.
* `pub async fn set_staging_gate(&self, options: &StagingGateOptions<'_>) -> Result<PasswordProtection>`: Changes the password page of the staging site and returns its current state.
* `pub async fn set_staging_guard(&self, options: &StagingGuardOptions) -> Result<SiteChange>`: Changes what the staging site may send out.
* `pub async fn set_staging_environment(&self, environment: &str) -> Result<SiteChange>`: Sets the environment type WordPress plugins see on the staging site.
  * `environment` - "staging" or "production".
* `pub async fn build_manifest(&self, options: &ManifestOptions<'_>) -> Result<UnsignedManifest>`: Builds a manifest of published files for the domain's agent to sign. Porkbun marks this as experimental.
* `pub async fn publish_manifest(&self, options: &ManifestPublishOptions<'_>) -> Result<PublishedManifest>`: Publishes a manifest from `build_manifest` with its signature.

### `porkbun::link_in_bio::LinkInBio`

Provides access to the Link in Bio page of a specific domain. Created via `Porkbun::link_in_bio("example.com")`.

* `pub async fn get(&self) -> Result<LinkInBioPage>`: Retrieves the page.
* `pub async fn create(&self, agree_to_nameserver_change: bool) -> Result<LinkInBioPage>`: Turns on a free page. Buy a paid one with `Hosting::create`.
  * `agree_to_nameserver_change` - Allows Porkbun to switch the domain to its own nameservers.
* `pub async fn update_profile(&self, options: &ProfileOptions<'_>) -> Result<LinkInBioPage>`: Changes the title, bio and avatar.
* `pub async fn add_link(&self, link: &LinkOptions<'_>, position: Option<&str>) -> Result<LinkResponse>`: Adds a link.
  * `position` - "top" or "bottom".
* `pub async fn edit_link(&self, id: i64, link: &LinkOptions<'_>) -> Result<LinkResponse>`: Changes a link. Unset fields keep their value.
* `pub async fn delete_link(&self, id: i64) -> Result<LinkInBioPage>`: Deletes a link.
* `pub async fn reorder_links(&self, ids: &[i64]) -> Result<LinkInBioPage>`: Sets the order of the links. `ids` names every link once.
* `pub async fn update_socials(&self, location: Option<&str>, socials: &[(&str, Option<&str>)]) -> Result<LinkInBioPage>`: Changes the social icons.
  * `location` - "top" or "bottom".
  * `socials` - A network such as "instagram" with a handle or URL. `None` removes it.
* `pub async fn update_appearance(&self, options: &AppearanceOptions<'_>) -> Result<LinkInBioPage>`: Changes the look of the page.
* `pub async fn update_settings(&self, options: &PageSettingsOptions<'_>) -> Result<LinkInBioPage>`: Changes the content warning and the tracking IDs.

### `porkbun::market::Market`

Provides access to domains for sale. Aftermarket and closeout prices are in US cents. Created via `Porkbun::market()`.

* `pub async fn listings(&self, options: &ListingOptions<'_>) -> Result<ListingResponse>`: Retrieves one page of Porkbun marketplace listings.
* `pub async fn aftermarket(&self, options: &AftermarketOptions<'_>) -> Result<AftermarketResponse>`: Searches the aftermarket.
* `pub async fn closeouts(&self, options: &CloseoutOptions<'_>) -> Result<CloseoutResponse>`: Searches expired domains on closeout.
* `pub async fn closeout(&self, domain: &str) -> Result<Option<Closeout>>`: Retrieves the closeout of one domain or `None` when it is not on closeout.
* `pub async fn buy_closeout(&self, domain: &str, options: &CloseoutBuyOptions<'_>) -> Result<CloseoutPurchase>`: Buys a domain on closeout.

### `porkbun::mock::Mock`

Provides access to the mock server, which needs no credentials. Created via `Porkbun::mock()`.

* `pub async fn endpoints(&self) -> Result<Vec<MockEndpoint>>`: Retrieves every endpoint the mock server knows.
* `pub async fn response(&self, path: &str, error: bool) -> Result<Value>`: Retrieves the example response of an endpoint.
  * `path` - The endpoint's path, such as "/dns/create/example.com".
  * `error` - Asks for the endpoint's error response, which is returned as an `Error`.

### `porkbun::sandbox::Sandbox`

Provides access to the sandbox account. Created via `Porkbun::sandbox()`.

* `pub async fn topup(&self, amount: Option<i64>) -> Result<SandboxTopup>`: Adds play money to the sandbox balance, in US cents.
* `pub async fn reset(&self) -> Result<SandboxReset>`: Deletes every sandbox domain and resets the balance.
* `pub async fn trigger_webhook(&self, event_type: &str, domain: Option<&str>) -> Result<SandboxWebhook>`: Sends a made-up event to the sandbox webhooks.
  * `event_type` - Such as "domain.registered".
  * `domain` - The domain the event names.

### `porkbun::ssl::Ssl`

Provides access to the SSL functionality of the Porkbun API. Created via `Porkbun::ssl("example.com")`.

* `pub async fn retrieve_bundle(&self) -> Result<SslBundleResponse>`: Retrieves the SSL certificate bundle for the specified domain, including the private key, full certificate chain and public key.

### `porkbun::webhooks::Webhooks`

Provides access to outbound webhooks. Created via `Porkbun::webhooks()`.

* `pub async fn event_types(&self) -> Result<Vec<String>>`: Retrieves the event types a webhook can receive.
* `pub async fn list(&self) -> Result<Vec<WebhookEndpoint>>`: Retrieves every webhook endpoint.
* `pub async fn get(&self, id: i64) -> Result<WebhookEndpoint>`: Retrieves one webhook endpoint.
* `pub async fn create(&self, url: &str, events: Option<&[&str]>) -> Result<WebhookEndpoint>`: Creates a webhook endpoint, which receives every event when `events` is `None`.
* `pub async fn update(&self, options: &WebhookUpdateOptions<'_>) -> Result<WebhookEndpoint>`: Changes a webhook endpoint.
* `pub async fn rotate_secret(&self, id: i64) -> Result<WebhookEndpoint>`: Replaces the secret that signs an endpoint's deliveries.
* `pub async fn test(&self, id: i64) -> Result<WebhookTest>`: Sends a test event to an endpoint.
* `pub async fn delete(&self, id: i64) -> Result<StatusResponse>`: Deletes a webhook endpoint.
* `pub async fn deliveries(&self, options: &DeliveryOptions<'_>) -> Result<DeliveryListResponse>`: Retrieves one page of deliveries.
* `pub async fn delivery(&self, id: i64) -> Result<WebhookDelivery>`: Retrieves one delivery.
* `pub async fn resend(&self, delivery_id: i64) -> Result<WebhookDelivery>`: Sends a delivery again.

## 3. Porkbun Types

### `porkbun::types::Auth`

`pub struct Auth`: Authentication credentials required for most API calls. `Debug` hides both keys.

* `pub secretapikey: String`
* `pub apikey: String`

### `porkbun::types::StatusResponse`

`pub struct StatusResponse`: A generic response indicating the status of an operation. Used by many endpoints that don't return additional data upon success.

* `pub status: String`
* `pub message: Option<String>`
* `pub code: Option<String>`: The machine-readable error code.
* `pub warnings: Vec<String>`

### `porkbun::types::PingResponse`

`pub struct PingResponse`: The response for a successful ping request.

* `pub status: String`
* `pub your_ip: String`
* `pub credentials_valid: Option<bool>`
* `pub account: Option<String>`: The account name.
* `pub scopes: Vec<String>`: What the API key may do.
* `pub domains: Vec<String>`: The domains the API key is limited to.

### `porkbun::types::IpResponse`

`pub struct IpResponse`: The caller's address as Porkbun sees it.

* `pub your_ip: String`
* `pub x_forwarded_for: Option<String>`

### `porkbun::types::Coupon`

`pub struct Coupon`: A discount on a TLD.

* `pub code: Option<String>`
* `pub max_per_user: Option<i64>`
* `pub first_year_only: Option<String>`: "yes" or "no".
* `pub r#type: Option<String>`: `amount` is in US dollars when this is "amount".
* `pub amount: Option<f64>`

### `porkbun::types::Payment`

`pub struct Payment<'a>`: How a purchase is paid for. The default uses the account credit.

* `pub pay_with: Option<&'a str>`: "usdc" or "card".
* `pub usdc_checkout_id: Option<&'a str>`
* `pub card_payment_id: Option<&'a str>`

### `porkbun::types::DryRunPreview`

`pub struct DryRunPreview`: What a write would do. Porkbun documents only the fields of domain orders, so the rest are in `details`. `Debug` names the fields in `details` without their values.

* `pub would_succeed: Option<bool>`
* `pub message: Option<String>`
* `pub details: HashMap<String, serde_json::Value>`

### `porkbun::types::TldPricing`

`pub struct TldPricing`: Represents the TLD pricing information.

* `pub registration: String`
* `pub renewal: String`
* `pub transfer: String`
* `pub special_type: Option<String>`
* `pub coupons: HashMap<String, Coupon>`: Keyed by order type, such as "registration".

### `porkbun::types::PricingResponse`

`pub struct PricingResponse`: The response containing pricing for all supported TLDs. The `pricing` field is a map where keys are the TLD (e.g., "com").

* `pub status: String`
* `pub pricing: HashMap<String, TldPricing>`
* `pub unsupported: Vec<String>`: The requested TLDs Porkbun does not sell.

### `porkbun::account::types::Balance`

`pub struct Balance`: The account credit balance.

* `pub balance: i64`
* `pub display: Option<String>`: Such as "$12.34".

### `porkbun::account::types::ApiSettings`

`pub struct ApiSettings`: The top-up settings the API uses.

* `pub monthly_spend_limit: Option<i64>`
* `pub low_balance_alert: Option<i64>`
* `pub auto_topup: Option<bool>`
* `pub topup_threshold: Option<i64>`
* `pub topup_amount: Option<i64>`

### `porkbun::account::types::SpendLimit`

`pub struct SpendLimit`: The monthly spend limit in force.

* `pub limit: Option<i64>`
* `pub source: Option<String>`: "account", "default" or "none".
* `pub spent: Option<i64>`
* `pub remaining: Option<i64>`

### `porkbun::account::types::TopupLimit`

`pub struct TopupLimit`: The top-up limit in force.

* `pub limit: Option<i64>`
* `pub source: Option<String>`: "account" or "default".
* `pub added: Option<i64>`

### `porkbun::account::types::ApiSettingsResponse`

`pub struct ApiSettingsResponse`: The response containing the API settings.

* `pub settings: ApiSettings`
* `pub monthly_spend: Option<i64>`
* `pub spend_limit: Option<SpendLimit>`
* `pub topup_limit: Option<TopupLimit>`

### `porkbun::account::types::Card`

`pub struct Card`: A payment card.

* `pub role: Option<String>`: "primary" or "backup".
* `pub r#type: Option<String>`: "card" or "link".
* `pub brand: Option<String>`
* `pub last4: Option<String>`
* `pub exp_month: Option<i32>`
* `pub exp_year: Option<i32>`
* `pub nickname: Option<String>`
* `pub status: Option<String>`: "active", "expired" or "declined".
* `pub last_decline_code: Option<String>`
* `pub decline_code: Option<String>`
* `pub retry_after: Option<String>`
* `pub used_for_topups: Option<bool>`

### `porkbun::account::types::AutoTopup`

`pub struct AutoTopup`: The automatic top-up settings.

* `pub enabled: bool`
* `pub threshold: Option<i64>`: The balance below which a top-up happens.
* `pub amount: Option<i64>`
* `pub effective_amount: Option<i64>`
* `pub default_amount: Option<i64>`
* `pub payment_method_on_file: Option<bool>`
* `pub cards: Vec<Card>`
* `pub balance: Option<i64>`
* `pub charges_today: Option<i64>`
* `pub charges_this_month: Option<i64>`
* `pub max_charges_per_day: Option<i64>`
* `pub max_charges_per_month: Option<i64>`
* `pub warnings: Vec<String>`

### `porkbun::account::types::AutoTopupOptions`

`pub struct AutoTopupOptions`: Options for changing automatic top-up.

* `pub enabled: bool`
* `pub threshold: Option<i64>`
* `pub amount: Option<i64>`

### `porkbun::account::types::TopupOptions`

`pub struct TopupOptions`: Options for adding to the balance. Only the card top-up works without an amount.

* `pub amount: Option<i64>`

### `porkbun::account::types::TopupResponse`

`pub struct TopupResponse`: The response after a card top-up.

* `pub charged: Option<i64>`
* `pub balance: Option<i64>`
* `pub order_id: Option<i64>`
* `pub used_default_amount: Option<bool>`
* `pub charges_today: Option<i64>`
* `pub charges_this_month: Option<i64>`
* `pub simulated: Option<bool>`
* `pub message: Option<String>`
* `pub card: Option<Card>`
* `pub used_backup: Option<bool>`
* `pub declined_first: Vec<Card>`

### `porkbun::account::types::CryptoTopup`

`pub struct CryptoTopup`: A started cryptocurrency payment.

* `pub checkout_id: Option<String>`
* `pub amount_cents: Option<i64>`
* `pub estimated_fee_cents: Option<i64>`
* `pub estimated_credit_cents: Option<i64>`
* `pub currency: Option<String>`
* `pub network: Option<String>`
* `pub pay_url: Option<String>`
* `pub x402_url: Option<String>`
* `pub expires_at: Option<String>`
* `pub message: Option<String>`

### `porkbun::account::types::CryptoTopupStatus`

`pub struct CryptoTopupStatus`: The state of a cryptocurrency payment.

* `pub checkout_id: Option<String>`
* `pub state: String`: "ACTIVE", "PROCESSING", "COMPLETED", "EXPIRED", "FAILED" or "DEACTIVATED".
* `pub credited: Option<bool>`
* `pub balance_cents: Option<i64>`

### `porkbun::account::types::MppTopup`

`pub struct MppTopup`: A started Machine Payments Protocol payment.

* `pub amount_cents: Option<i64>`
* `pub pay_url: Option<String>`
* `pub expires_at: Option<String>`
* `pub protocol: Option<String>`
* `pub methods: Vec<String>`
* `pub message: Option<String>`

### `porkbun::account::types::ListInvoicesOptions`

`pub struct ListInvoicesOptions`: Filters for listing invoices.

* `pub year: Option<i32>`
* `pub start: Option<u64>`
* `pub limit: Option<u64>`

### `porkbun::account::types::InvoiceSummary`

`pub struct InvoiceSummary`: An invoice in a list.

* `pub id: i64`
* `pub date: Option<String>`
* `pub state: Option<String>`: "PAID", "PARTIALLY_REFUNDED", "REFUNDED" or "UNPAID".
* `pub total_cents: Option<i64>`
* `pub item_count: Option<i64>`
* `pub domains: Vec<String>`
* `pub url: Option<String>`

### `porkbun::account::types::InvoiceListResponse`

`pub struct InvoiceListResponse`: One page of invoices.

* `pub invoices: Vec<InvoiceSummary>`
* `pub total: Option<u64>`
* `pub start: Option<u64>`
* `pub limit: Option<u64>`
* `pub years: Vec<i32>`

### `porkbun::account::types::BillTo`

`pub struct BillTo`: Who an invoice is made out to.

* `pub company: Option<String>`
* `pub name: Option<String>`
* `pub address: Option<String>`
* `pub vat: Option<String>`

### `porkbun::account::types::InvoiceItem`

`pub struct InvoiceItem`: One line of an invoice.

* `pub domain: Option<String>`
* `pub product: Option<String>`
* `pub r#type: Option<String>`
* `pub years: Option<i32>`
* `pub expires: Option<String>`
* `pub status: Option<String>`
* `pub price_cents: Option<i64>`
* `pub discount_cents: Option<i64>`
* `pub tags: Vec<String>`

### `porkbun::account::types::Invoice`

`pub struct Invoice`: An invoice. `Debug` hides the download link, which works without signing in.

* `pub id: i64`
* `pub date: Option<String>`
* `pub state: Option<String>`
* `pub bill_to: Option<BillTo>`
* `pub payment_methods: Vec<String>`
* `pub items: Vec<InvoiceItem>`
* `pub gross_cents: Option<i64>`
* `pub refunded_cents: Option<i64>`
* `pub total_cents: Option<i64>`
* `pub currency: Option<String>`
* `pub url: Option<String>`
* `pub pdf_url: Option<String>`
* `pub download_url: Option<String>`
* `pub download_expires: Option<String>`

### `porkbun::account::types::InvoicePdf`

`pub struct InvoicePdf`: An invoice as a PDF. `Debug` hides the content and the download link.

* `pub filename: Option<String>`
* `pub content_type: Option<String>`
* `pub size_bytes: Option<u64>`
* `pub content_base64: String`
* `pub download_url: Option<String>`
* `pub download_expires: Option<String>`

### `porkbun::account::types::InviteOptions`

`pub struct InviteOptions<'a>`: Options for inviting a person.

* `pub email: Option<&'a str>`
* `pub return_url: Option<&'a str>`

### `porkbun::account::types::Invite`

`pub struct Invite`: An invite to open an account. `Debug` hides the token and the URL that carries it.

* `pub invite_token: String`
* `pub invite_url: String`
* `pub expires: String`

### `porkbun::account::types::InviteStatus`

`pub struct InviteStatus`: The state of an invite.

* `pub invite_status: String`: "PENDING", "ACCEPTED" or "EXPIRED".
* `pub new_account_id: Option<i64>`

### `porkbun::account::types::VerificationCode`

`pub struct VerificationCode`: The outcome of asking for a verification code.

* `pub sent: Option<bool>`
* `pub code_already_sent: Option<bool>`
* `pub already_verified: Option<bool>`
* `pub channel: Option<String>`
* `pub sent_to: Option<String>`: The masked phone number or email address.
* `pub expires_in_minutes: Option<i64>`
* `pub retry_after_seconds: Option<i64>`
* `pub message: Option<String>`
* `pub phone_verified: Option<bool>`

### `porkbun::account::types::VerificationResult`

`pub struct VerificationResult`: The outcome of confirming a verification code.

* `pub verified: Option<bool>`
* `pub already_verified: Option<bool>`
* `pub phone_verified: Option<bool>`
* `pub email_verified: Option<bool>`
* `pub message: Option<String>`

### `porkbun::agents::types::AgentCapability`

`pub enum AgentCapability<'a>`: What an agent can do.

* `Name(&'a str)`
* `Tagged { name: &'a str, tags: Vec<&'a str> }`

### `porkbun::agents::types::AgentRegistration`

`pub struct AgentRegistration<'a>`: Options for registering an agent.

* `pub endpoint_url: &'a str`
* `pub identity_csr_pem: &'a str`: The certificate request for the agent's identity key.
* `pub version: Option<&'a str>`
* `pub protocol: Option<&'a str>`: "MCP", "A2A" or "HTTP-API".
* `pub display_name: Option<&'a str>`
* `pub description: Option<&'a str>`
* `pub capabilities: Option<Vec<AgentCapability<'a>>>`
* `pub meta_data_url: Option<&'a str>`
* `pub transports: Option<Vec<&'a str>>`
* `pub agent_host: Option<&'a str>`
* `pub server_certificate_pem: Option<&'a str>`

### `porkbun::agents::types::AgentDnsResult`

`pub struct AgentDnsResult`: A DNS record the registry looks for.

* `pub name: Option<String>`
* `pub r#type: Option<String>`
* `pub value: Option<String>`
* `pub published: Option<bool>`
* `pub message: Option<String>`

### `porkbun::agents::types::AgentProgress`

`pub struct AgentProgress`: The response after registering or advancing an agent.

* `pub agent_status: Option<String>`: "PENDING_VALIDATION", "PENDING_DNS", "PENDING_CERTS", "ACTIVE" or "REVOKED".
* `pub agent_id: Option<String>`
* `pub ans_name: Option<String>`
* `pub dns_results: Vec<AgentDnsResult>`

### `porkbun::agents::types::Agent`

`pub struct Agent`: A registered agent.

* `pub agent_id: String`
* `pub ans_name: Option<String>`: Such as "ans://v1.0.0.agent.example.com".
* `pub host: Option<String>`
* `pub version: Option<String>`
* `pub status: Option<String>`: "PENDING_VALIDATION", "PENDING_DNS", "PENDING_CERTS", "ACTIVE", "REVOKED" or "LEGACY".
* `pub cert_expires: Option<String>`
* `pub created_at: Option<String>`

### `porkbun::agents::types::AgentProofs`

`pub struct AgentProofs`: What a check could prove. Each field is "pass", "fail" or "unknown".

* `pub identity: Option<String>`
* `pub liveness: Option<String>`
* `pub possession: Option<String>`

### `porkbun::agents::types::AgentLog`

`pub struct AgentLog`: The transparency log a check read.

* `pub host: Option<String>`
* `pub registry: Option<String>`

### `porkbun::agents::types::AgentCheckStep`

`pub struct AgentCheckStep`: One step of a check.

* `pub id: Option<String>`
* `pub label: Option<String>`
* `pub result: Option<String>`: "pass", "fail", "skip" or "unreachable".
* `pub severity: Option<String>`: "verdict" or "evidence".
* `pub detail: Option<String>`

### `porkbun::agents::types::AgentCheck`

`pub struct AgentCheck`: The result of checking an agent.

* `pub verdict: String`: "PASS", "FAIL" or "INCONCLUSIVE".
* `pub proofs: Option<AgentProofs>`
* `pub log: Option<AgentLog>`
* `pub checks: Vec<AgentCheckStep>`
* `pub warnings: Vec<String>`
* `pub dnssec_offer: Option<String>`

### `porkbun::agents::types::AgentRevocation`

`pub struct AgentRevocation<'a>`: Options for revoking an agent.

* `pub reason: Option<&'a str>`: "CESSATION_OF_OPERATION", "KEY_COMPROMISE", "AFFILIATION_CHANGED", "SUPERSEDED" or "PRIVILEGE_WITHDRAWN".
* `pub comments: Option<&'a str>`

### `porkbun::agents::types::AgentRevoked`

`pub struct AgentRevoked`: The response after revoking an agent.

* `pub agent_status: Option<String>`
* `pub manual_dns_cleanup: Vec<String>`: DNS records that have to be deleted by hand.
* `pub already_revoked: Option<bool>`

### `porkbun::agents::types::AgentDnssec`

`pub struct AgentDnssec`: The response after turning on DNSSEC.

* `pub domain: Option<String>`
* `pub message: Option<String>`

### `porkbun::agents::types::AgentSearchOptions`

`pub struct AgentSearchOptions<'a>`: Filters for searching the agent directory.

* `pub query: &'a str`
* `pub tags: Option<Vec<&'a str>>`
* `pub capabilities: Option<Vec<&'a str>>`
* `pub page_size: Option<u32>`
* `pub page_token: Option<&'a str>`

### `porkbun::agents::types::AgentSearchResult`

`pub struct AgentSearchResult`: An agent in the directory. Its publisher wrote the text.

* `pub ans_name: Option<String>`
* `pub display_name: Option<String>`
* `pub description: Option<String>`
* `pub version: Option<String>`
* `pub r#type: Option<String>`
* `pub agent_url: Option<String>`
* `pub capabilities: Vec<Value>`: Porkbun does not document the shape of an entry.
* `pub tags: Vec<String>`
* `pub updated_at: Option<String>`
* `pub score: Option<i64>`

### `porkbun::agents::types::AgentSearchResponse`

`pub struct AgentSearchResponse`: One page of search results.

* `pub results: Vec<AgentSearchResult>`
* `pub page_token: Option<String>`

### `porkbun::agents::types::AgentEndpoint`

`pub struct AgentEndpoint`: An endpoint an agent publishes in DNS.

* `pub profile: Option<String>`: "ANS_TXT" or "ANS_DNSAID".
* `pub protocol: Option<String>`
* `pub url: Option<String>`
* `pub port: Option<u16>`
* `pub metadata_url: Option<String>`

### `porkbun::agents::types::LoggedCertificate`

`pub struct LoggedCertificate`: A certificate in the transparency log.

* `pub fingerprint: Option<String>`
* `pub not_after: Option<String>`
* `pub r#type: Option<String>`

### `porkbun::agents::types::HostCheck`

`pub struct HostCheck`: The result of checking a host from public data.

* `pub host: Option<String>`
* `pub verdict: String`: "PASS", "FAIL" or "INCONCLUSIVE".
* `pub proofs: Option<AgentProofs>`
* `pub log: Option<AgentLog>`
* `pub ans_name: Option<String>`
* `pub agent_id: Option<String>`
* `pub agent_status: Option<String>`
* `pub agent_url: Option<String>`
* `pub endpoints: Vec<AgentEndpoint>`
* `pub expires_at: Option<String>`
* `pub identity_certs: Vec<LoggedCertificate>`
* `pub checks: Vec<AgentCheckStep>`
* `pub warnings: Vec<String>`
* `pub checked_at: Option<String>`
* `pub cached: Option<bool>`

### `porkbun::agents::types::IdentityCertificate`

`pub struct IdentityCertificate`: An identity certificate of an agent.

* `pub fingerprint: Option<String>`
* `pub certificate_pem: Option<String>`
* `pub chain_pem: Option<String>`
* `pub x5c: Option<String>`: The certificate as base64 DER, for a JWS header.
* `pub key_type: Option<String>`
* `pub signs_with: Option<String>`
* `pub valid_from: Option<String>`
* `pub valid_to: Option<String>`
* `pub serial_number: Option<String>`
* `pub issuer: Option<String>`
* `pub newest: Option<bool>`

### `porkbun::agents::types::AgentCertificates`

`pub struct AgentCertificates`: The identity certificates of an agent, newest first.

* `pub agent_id: Option<String>`
* `pub ans_name: Option<String>`
* `pub csr_status: Option<String>`: Set after a rotation.
* `pub identity_root_url: Option<String>`
* `pub identity_certificates: Vec<IdentityCertificate>`
* `pub note: Option<String>`

### `porkbun::agents::types::ManifestSigner`

`pub struct ManifestSigner`: Who signed a manifest.

* `pub ans_name: Option<String>`
* `pub fingerprint: Option<String>`

### `porkbun::agents::types::ManifestAgent`

`pub struct ManifestAgent`: The agent a manifest names.

* `pub host: Option<String>`
* `pub ans_name: Option<String>`
* `pub agent_id: Option<String>`

### `porkbun::agents::types::ArtifactCheck`

`pub struct ArtifactCheck`: One file a manifest lists.

* `pub name: Option<String>`
* `pub href: Option<String>`
* `pub expected: Option<String>`
* `pub actual: Option<String>`
* `pub result: Option<String>`: "pass", "fail" or "skip".
* `pub detail: Option<String>`

### `porkbun::agents::types::ManifestCheck`

`pub struct ManifestCheck`: The result of checking a manifest.

* `pub authentic: bool`
* `pub inconclusive: Option<bool>`
* `pub manifest_sha256: Option<String>`
* `pub manifest_bytes: Option<u64>`
* `pub artifacts_ok: Option<bool>`
* `pub pending_publish: Option<bool>`
* `pub superseded: Option<bool>`
* `pub signed_by: Option<ManifestSigner>`
* `pub agent: Option<ManifestAgent>`
* `pub agent_live: Option<bool>`
* `pub agent_status: Option<String>`
* `pub agent_verdict: Option<String>`: "PASS", "FAIL" or "INCONCLUSIVE".
* `pub checks: Vec<AgentCheckStep>`
* `pub artifacts: Vec<ArtifactCheck>`
* `pub warnings: Vec<String>`
* `pub checked_at: Option<String>`
* `pub cached: Option<bool>`

### `porkbun::agents::types::ArtifactProvenance`

`pub struct ArtifactProvenance`: The result of checking who published a file.

* `pub url: Option<String>`
* `pub provenance: String`: "verified", "altered", "unclaimed", "none" or "inconclusive".
* `pub discovered_via: Option<String>`: "marker", "link-header", "link-tag" or "well-known".
* `pub manifest_url: Option<String>`
* `pub sha256: Option<String>`
* `pub expected_sha256: Option<String>`
* `pub signed_by: Option<Value>`: Porkbun does not document this field's shape.
* `pub manifest_signed_by: Option<Value>`: Porkbun does not document this field's shape.
* `pub identical_to: Option<String>`
* `pub superseded: Option<bool>`
* `pub pending_publish: Option<bool>`
* `pub agent: Option<Value>`: Porkbun does not document this field's shape.
* `pub manifest: Option<Value>`: Porkbun does not document this field's shape.
* `pub warnings: Vec<String>`
* `pub checked_at: Option<String>`
* `pub cached: Option<bool>`

### `porkbun::api_keys::types::ApiKeyRequestOptions`

`pub struct ApiKeyRequestOptions<'a>`: Options for asking a user for an API key.

* `pub name: Option<&'a str>`: The app name the user sees.
* `pub code_challenge: Option<&'a str>`: The PKCE challenge.
* `pub code_challenge_method: Option<&'a str>`: "S256".
* `pub sandbox: Option<bool>`
* `pub return_url: Option<&'a str>`
* `pub scopes: Option<Vec<&'a str>>`: Any of "read", "dns", "domains", "email", "hosting", "purchase", "funding" and "account".
* `pub domains: Option<Vec<&'a str>>`

### `porkbun::api_keys::types::ApiKeyRequest`

`pub struct ApiKeyRequest`: A started request for an API key. `Debug` hides the token and the URL that carries it.

* `pub request_token: String`
* `pub auth_url: Option<String>`
* `pub expiration: Option<String>`
* `pub delivery_mode: Option<String>`
* `pub message: Option<String>`
* `pub domains: Vec<String>`

### `porkbun::api_keys::types::ApiKeyGrant`

`pub struct ApiKeyGrant`: The state of a requested API key. `Debug` hides both keys.

* `pub status: String`: "SUCCESS" or "PENDING".
* `pub apikey: Option<String>`
* `pub secretapikey: Option<String>`
* `pub message: Option<String>`
* `pub scopes: Vec<String>`
* `pub domains: Vec<String>`

### `porkbun::api_keys::types::ApiKeyClaim`

`pub struct ApiKeyClaim`: A key claimed from a share. `Debug` hides both keys.

* `pub apikey: String`
* `pub secretapikey: String`
* `pub domain: Option<String>`
* `pub permissions: Option<String>`
* `pub message: Option<String>`
* `pub access_until: Option<String>`

### `porkbun::api_keys::types::ApiKeyRevocation`

`pub struct ApiKeyRevocation`: The key that was revoked.

* `pub message: Option<String>`

### `porkbun::api_keys::types::ApiKeyShareOptions`

`pub struct ApiKeyShareOptions<'a>`: Options for sharing a domain.

* `pub domain: &'a str`
* `pub shared_with: &'a str`
* `pub claim_hours: Option<u32>`
* `pub access_hours: Option<u32>`

### `porkbun::api_keys::types::ApiKeyShareResponse`

`pub struct ApiKeyShareResponse`: The response after sharing a domain.

* `pub share_id: Option<i64>`
* `pub domain: Option<String>`
* `pub shared_with: Option<String>`
* `pub approve_url: Option<String>`: Where the account owner approves the share.
* `pub expires: Option<String>`
* `pub message: Option<String>`
* `pub access_hours: Option<u32>`

### `porkbun::api_keys::types::ApiKeyShare`

`pub struct ApiKeyShare`: A share of one domain. `Debug` hides the share code and the links that carry it.

* `pub id: i64`
* `pub domain: Option<String>`
* `pub shared_with: Option<String>`
* `pub permissions: Option<String>`
* `pub status: Option<String>`: "PENDING", "ACTIVE", "CLAIMED", "REVOKED" or "EXPIRED".
* `pub created: Option<String>`
* `pub expires: Option<String>`
* `pub approved: Option<String>`
* `pub claimed: Option<String>`
* `pub claimed_via: Option<String>`
* `pub share_url: Option<String>`
* `pub qr_code_url: Option<String>`
* `pub share_code: Option<String>`
* `pub handoff_prompt: Option<String>`
* `pub access_hours: Option<u32>`
* `pub access_until: Option<String>`

### `porkbun::cloudflare::types::ZoneSettingsOptions`

`pub struct ZoneSettingsOptions<'a>`: Options for changing zone settings. Unset fields keep their value.

* `pub ssl: Option<&'a str>`: "off", "flexible", "full" or "strict".
* `pub always_use_https: Option<&'a str>`: "on" or "off".
* `pub automatic_https_rewrites: Option<&'a str>`: "on" or "off".
* `pub min_tls_version: Option<&'a str>`: "1.0", "1.1", "1.2" or "1.3".
* `pub development_mode: Option<&'a str>`: "on" or "off".
* `pub cache_level: Option<&'a str>`: "aggressive", "basic" or "simplified".

### `porkbun::cloudflare::types::CloudflareRecordOptions`

`pub struct CloudflareRecordOptions<'a>`: Options for creating or changing a DNS record at Cloudflare.

* `pub r#type: Option<&'a str>`
* `pub name: Option<&'a str>`: The full name, a bare label or "@" for the domain itself.
* `pub content: Option<&'a str>`
* `pub ttl: Option<i64>`
* `pub priority: Option<i64>`: Required for an MX record.
* `pub proxied: Option<bool>`: Only for A, AAAA and CNAME records.
* `pub comment: Option<&'a str>`
* `pub data: Option<Value>`: The parts of a structured record such as SRV or CAA, in Cloudflare's own format.

### `porkbun::dns::types::DnsRecord`

`pub struct DnsRecord`: Represents a single DNS record returned by the API.

* `pub id: String`
* `pub name: String`
* `pub r#type: String`
* `pub content: String`
* `pub ttl: String`
* `pub prio: String`: Empty when the record has no priority.
* `pub notes: Option<String>`

### `porkbun::dns::types::DnsRecordListResponse`

`pub struct DnsRecordListResponse`: The response from retrieving a list of DNS records.

* `pub status: String`
* `pub cloudflare: Option<String>`: "enabled" or "disabled".
* `pub records: Vec<DnsRecord>`

### `porkbun::dns::types::DnsRecordCreateOptions`

`pub struct DnsRecordCreateOptions<'a>`: The public-facing options for creating a new DNS record. This struct is provided by the user to the `create_record` method.

* `pub name: Option<&'a str>`
* `pub r#type: &'a str`
* `pub content: &'a str`
* `pub ttl: Option<&'a str>`
* `pub prio: Option<&'a str>`
* `pub notes: Option<&'a str>`

### `porkbun::dns::types::DnsRecordCreateResponse`

`pub struct DnsRecordCreateResponse`: The response after successfully creating a DNS record.

* `pub status: String`
* `pub id: u64`
* `pub warnings: Vec<String>`

### `porkbun::dns::types::DnsRecordEditOptions`

`pub struct DnsRecordEditOptions<'a>`: Options for editing a DNS record. Use `DnsRecordEditOptions::default()` to create an empty set of options, then set the fields you wish to change.

* `pub name: Option<&'a str>`
* `pub r#type: Option<&'a str>`
* `pub content: Option<&'a str>`
* `pub ttl: Option<&'a str>`
* `pub prio: Option<&'a str>`
* `pub notes: Option<&'a str>`

### `porkbun::dns::types::DnsRecordBulkEditOptions`

`pub struct DnsRecordBulkEditOptions<'a>`: Options for editing every record of one type and subdomain.

* `pub content: &'a str`
* `pub ttl: Option<&'a str>`
* `pub prio: Option<&'a str>`
* `pub notes: Option<&'a str>`

### `porkbun::dns::types::DnssecRecord`

`pub struct DnssecRecord`: Represents a single DNSSEC record.

* `pub key_tag: String`
* `pub alg: String`
* `pub digest_type: String`
* `pub digest: String`
* `pub max_sig_life: Option<String>`
* `pub key_data_flags: Option<String>`
* `pub key_data_protocol: Option<String>`
* `pub key_data_algo: Option<String>`
* `pub key_data_pub_key: Option<String>`

### `porkbun::dns::types::DnssecRecordListResponse`

`pub struct DnssecRecordListResponse`: The response from retrieving a list of DNSSEC records. The API returns a map where the key is the record's keyTag.

* `pub status: String`
* `pub records: std::collections::HashMap<String, DnssecRecord>`

### `porkbun::dns::types::ZoneRecord`

`pub struct ZoneRecord`: A DNS record as history, scans and imports hold it.

* `pub name: String`: The full name, such as "www.example.com".
* `pub r#type: String`
* `pub content: String`
* `pub ttl: Option<i64>`
* `pub prio: Option<i64>`

### `porkbun::dns::types::PreflightCheck`

`pub struct PreflightCheck`: One check of a preflight.

* `pub id: Option<String>`
* `pub severity: Option<String>`: "blocker", "warning" or "info".
* `pub ok: Option<bool>`
* `pub title: Option<String>`
* `pub detail: Option<String>`
* `pub next_action: Option<String>`

### `porkbun::dns::types::DnsPreflight`

`pub struct DnsPreflight`: Whether a DNS change is safe to make.

* `pub intent: Option<String>`
* `pub safe: bool`
* `pub blockers: Vec<String>`
* `pub warnings: Vec<String>`
* `pub checks: Vec<PreflightCheck>`

### `porkbun::dns::types::RestorePoint`

`pub struct RestorePoint`: A saved state of the zone.

* `pub id: i64`
* `pub taken_at: Option<String>`
* `pub reason: Option<String>`
* `pub source: Option<String>`
* `pub record_count: Option<u64>`
* `pub matches_live: Option<bool>`

### `porkbun::dns::types::DnsDiff`

`pub struct DnsDiff`: How the zone differs from a saved state.

* `pub snapshot: Option<RestorePoint>`
* `pub missing: Vec<ZoneRecord>`: Records the saved state has and the zone does not.
* `pub extra: Vec<ZoneRecord>`: Records the zone has and the saved state does not.
* `pub in_sync: Option<bool>`

### `porkbun::dns::types::DnsRestoreOptions`

`pub struct DnsRestoreOptions`: Options for restoring a saved state.

* `pub snapshot_id: i64`
* `pub prune: Option<bool>`: Deletes records the saved state does not have.

### `porkbun::dns::types::RestoreFailure`

`pub struct RestoreFailure`: A record that could not be restored.

* `pub name: Option<String>`
* `pub r#type: Option<String>`
* `pub reason: Option<String>`

### `porkbun::dns::types::DnsRestoreResponse`

`pub struct DnsRestoreResponse`: The response after restoring a saved state.

* `pub restored_from: Option<i64>`
* `pub previous_state_saved_as: Option<i64>`: The restore point holding the zone as it was before.
* `pub restored: Option<u64>`
* `pub removed: Option<u64>`
* `pub failed: Vec<RestoreFailure>`
* `pub warnings: Vec<String>`

### `porkbun::dns::types::DnsImportResponse`

`pub struct DnsImportResponse`: The response after importing records.

* `pub created: Option<u64>`
* `pub skipped: Option<u64>`
* `pub failed: Option<u64>`
* `pub failures: Vec<Value>`: Porkbun does not document the shape of an entry.
* `pub warnings: Vec<String>`

### `porkbun::domain::types::NameserverListResponse`

`pub struct NameserverListResponse`: Response for a request to get nameservers.

* `pub status: String`
* `pub ns: Vec<String>`

### `porkbun::domain::types::Label`

`pub struct Label`: A label associated with a domain.

* `pub id: String`
* `pub title: String`
* `pub color: String`

### `porkbun::domain::types::DomainInfo`

`pub struct DomainInfo`: Detailed information about a single domain in an account.

* `pub domain: String`
* `pub status: String`
* `pub tld: String`
* `pub create_date: String`
* `pub expire_date: String`
* `pub security_lock: String`: "1" or "0".
* `pub whois_privacy: String`: "1" or "0".
* `pub auto_renew: u8`: 1 or 0.
* `pub not_local: u8`: 1 or 0.
* `pub api_access: u8`: 1 or 0. API calls that change the domain need 1.
* `pub added_date: Option<String>`
* `pub labels: Vec<Label>`

### `porkbun::domain::types::DomainListResponse`

`pub struct DomainListResponse`: The response containing a list of domains.

* `pub status: String`
* `pub domains: Vec<DomainInfo>`

### `porkbun::domain::types::UrlForwardRecord`

`pub struct UrlForwardRecord`: A URL forwarding record.

* `pub id: String`
* `pub subdomain: String`
* `pub location: String`
* `pub r#type: String`: "temporary", "permanent" or "masked".
* `pub redirect_type: Option<String>`: "301", "302", "307" or "masked". When set on a new forward it replaces `type`.
* `pub include_path: String`
* `pub wildcard: String`

### `porkbun::domain::types::UrlForwardListResponse`

`pub struct UrlForwardListResponse`: The response containing a list of URL forwarding records.

* `pub status: String`
* `pub forwards: Vec<UrlForwardRecord>`

### `porkbun::domain::types::PriceInfo`

`pub struct PriceInfo`: Pricing details for a specific action (renewal, transfer).

* `pub r#type: String`
* `pub price: String`
* `pub regular_price: String`

### `porkbun::domain::types::AdditionalPricing`

`pub struct AdditionalPricing`: Contains pricing for additional domain actions.

* `pub renewal: PriceInfo`
* `pub transfer: PriceInfo`

### `porkbun::domain::types::DomainAvailability`

`pub struct DomainAvailability`: Detailed availability information for a domain.

* `pub avail: String`
* `pub r#type: String`
* `pub price: String`
* `pub first_year_promo: String`
* `pub regular_price: String`
* `pub premium: String`
* `pub additional: AdditionalPricing`
* `pub min_duration: Option<u32>`: In years.
* `pub in_your_account: Option<bool>`
* `pub note: Option<String>`

### `porkbun::domain::types::RateLimitInfo`

`pub struct RateLimitInfo`: Information about rate limits for domain checks.

* `pub ttl: String`
* `pub limit: String`
* `pub used: u64`
* `pub natural_language: String`

### `porkbun::domain::types::DomainCheckResponse`

`pub struct DomainCheckResponse`: The full response for a domain availability check.

* `pub status: String`
* `pub response: DomainAvailability`
* `pub limits: RateLimitInfo`

### `porkbun::domain::types::GlueRecordIps`

`pub struct GlueRecordIps`: Represents the v4 and v6 IPs for a glue record host.

* `pub v6: Vec<IpAddr>`
* `pub v4: Vec<IpAddr>`

### `porkbun::domain::types::GlueRecordListResponse`

`pub struct GlueRecordListResponse`: The response containing a list of glue records for a domain.

* `pub status: String`
* `pub hosts: Vec<(String, GlueRecordIps)>`

### `porkbun::domain::types::RegisterOptions`

`pub struct RegisterOptions<'a>`: Options for registering a domain.

* `pub cost: i64`: The expected price in US cents, which must match.
* `pub idn_language: Option<&'a str>`
* `pub whois_privacy: Option<bool>`
* `pub payment: Payment<'a>`

### `porkbun::domain::types::RenewOptions`

`pub struct RenewOptions<'a>`: Options for renewing a domain.

* `pub cost: i64`: The expected price in US cents, which must match.
* `pub payment: Payment<'a>`

### `porkbun::domain::types::TransferOptions`

`pub struct TransferOptions<'a>`: Options for transferring a domain in. `Debug` hides the auth code.

* `pub auth_code: &'a str`
* `pub cost: i64`: The expected price in US cents, which must match.
* `pub hold_for_dns_setup: Option<bool>`: Waits for `Domain::start_transfer`, so DNS can be set up first.
* `pub payment: Payment<'a>`

### `porkbun::domain::types::DomainOrder`

`pub struct DomainOrder`: The response after registering, renewing or transferring a domain. Amounts are in US cents.

* `pub domain: Option<String>`
* `pub cost: Option<i64>`
* `pub order_id: Option<i64>`
* `pub transfer_id: Option<i64>`: Set after a transfer.
* `pub expiration_date: Option<String>`: Set after a renewal.
* `pub balance: Option<i64>`
* `pub message: Option<String>`
* `pub request_id: Option<String>`

### `porkbun::domain::types::OrderPreview`

`pub struct OrderPreview`: What an order would do and cost, without placing it. Amounts are in US cents.

* `pub would_succeed: bool`
* `pub operation: String`: "registration", "renewal" or "transfer".
* `pub domain: String`
* `pub tld: Option<String>`
* `pub premium: Option<bool>`
* `pub duration: Option<u32>`: In years.
* `pub cost: i64`
* `pub balance: Option<i64>`
* `pub sufficient_funds: Option<bool>`
* `pub monthly_spend_limit: Option<i64>`
* `pub monthly_spend_so_far: Option<i64>`
* `pub within_monthly_spend_limit: Option<bool>`
* `pub message: Option<String>`
* `pub request_id: Option<String>`

### `porkbun::domain::types::TransferSetup`

`pub struct TransferSetup`: The DNS setup of a held transfer.

* `pub domain: Option<String>`
* `pub held: u8`: 1 or 0.
* `pub zone_ready: u8`: 1 or 0.
* `pub record_count: Option<u64>`
* `pub dnssec: u8`: 1 or 0.
* `pub porkbun_nameservers: Vec<String>`
* `pub transfer: Option<Value>`: Porkbun does not document this field's shape.
* `pub delegation: Option<Value>`: Porkbun does not document this field's shape.
* `pub next_step: Option<Value>`: Porkbun does not document this field's shape.

### `porkbun::domain::types::TransferPreparation`

`pub struct TransferPreparation`: The response after preparing DNS for a transfer.

* `pub domain: Option<String>`
* `pub zone_ready: Option<bool>`
* `pub record_count: Option<u64>`
* `pub message: Option<String>`
* `pub porkbun_nameservers: Vec<String>`

### `porkbun::domain::types::TransferCancellation`

`pub struct TransferCancellation`: The response after cancelling a transfer.

* `pub cancelled: Option<bool>`
* `pub previous_status: Option<String>`
* `pub transfer_status: Option<String>`
* `pub withdrawn_at_registry: Option<bool>`
* `pub refunded: Option<bool>`
* `pub refund_amount: Option<i64>`: In US cents.
* `pub order_id: Option<i64>`
* `pub message: Option<String>`

### `porkbun::domain::types::TransferAuthCodeUpdate`

`pub struct TransferAuthCodeUpdate`: The response after changing the auth code of a transfer.

* `pub auth_code_valid: Option<bool>`
* `pub previous_status: Option<String>`
* `pub transfer_status: Option<String>`
* `pub message: Option<String>`

### `porkbun::domain::types::Contact`

`pub struct Contact`: A contact of a domain.

* `pub first_name: Option<String>`
* `pub last_name: Option<String>`
* `pub organization: Option<String>`
* `pub address1: Option<String>`
* `pub address2: Option<String>`
* `pub address3: Option<String>`
* `pub city: Option<String>`
* `pub state: Option<String>`
* `pub postal_code: Option<String>`
* `pub country: Option<String>`: The ISO 3166-1 alpha-2 code.
* `pub phone: Option<String>`
* `pub phone_country_code: Option<String>`
* `pub fax: Option<String>`
* `pub email: Option<String>`

### `porkbun::domain::types::Contacts`

`pub struct Contacts`: The contacts of a domain by role.

* `pub registrant: Option<Contact>`
* `pub admin: Option<Contact>`
* `pub tech: Option<Contact>`
* `pub billing: Option<Contact>`

### `porkbun::domain::types::UpdateContactsOptions`

`pub struct UpdateContactsOptions<'a>`: Options for changing the contacts of a domain. Set `contacts` or `contact`.

* `pub contacts: Option<Contacts>`
* `pub contact: Option<Contact>`: One contact for every role.
* `pub address_validation_choice: Option<&'a str>`: "accept_suggestion" or "use_as_entered".

### `porkbun::domain::types::UpdateContactsResponse`

`pub struct UpdateContactsResponse`: The response after changing contacts.

* `pub message: Option<String>`
* `pub registrant_changed: Option<bool>`

### `porkbun::domains::types::ListDomainsOptions`

`pub struct ListDomainsOptions<'a>`: Filters for listing domains. The default matches every domain. Dates are `YYYY-MM-DD`.

* `pub start: Option<u64>`
* `pub include_labels: Option<&'a str>`: "yes" or "no".
* `pub domain: Option<&'a str>`
* `pub name_contains: Option<&'a str>`
* `pub expiring_within_days: Option<u32>`
* `pub added_after: Option<&'a str>`
* `pub added_before: Option<&'a str>`
* `pub created_after: Option<&'a str>`
* `pub created_before: Option<&'a str>`
* `pub expires_after: Option<&'a str>`
* `pub expires_before: Option<&'a str>`
* `pub tlds: Option<Vec<&'a str>>`
* `pub auto_renew: Option<&'a str>`: "yes" or "no".
* `pub api_access: Option<&'a str>`: "yes" or "no".
* `pub sort_name: Option<&'a str>`: "domain", "tld", "create_date", "added_date" or "expire_date".
* `pub sort_direction: Option<&'a str>`: "asc" or "desc".

### `porkbun::domains::types::BulkCheckResponse`

`pub struct BulkCheckResponse`: The result of checking several domains.

* `pub checked: Option<u64>`
* `pub domains: HashMap<String, DomainAvailability>`: Keyed by domain name.
* `pub unresolved: Vec<String>`: Domains whose registry did not answer.
* `pub invalid: Vec<Value>`: Rejected names. Porkbun does not document the shape of an entry.

### `porkbun::domains::types::AutoRenewResult`

`pub struct AutoRenewResult`: The outcome for one domain.

* `pub status: String`
* `pub message: Option<String>`

### `porkbun::domains::types::AutoRenewResponse`

`pub struct AutoRenewResponse`: The response after changing automatic renewal.

* `pub results: HashMap<String, AutoRenewResult>`: Keyed by domain name.

### `porkbun::domains::types::Transfer`

`pub struct Transfer`: A transfer into the account.

* `pub domain: String`
* `pub status: String`: Such as "PENDINGTRANSFER" or "DONE".
* `pub status_description: Option<String>`
* `pub transfer_date: Option<String>`
* `pub order_id: Option<i64>`

### `porkbun::domains::types::RegistrationRequirements`

`pub struct RegistrationRequirements`: What a TLD requires to register a domain.

* `pub tld: Option<String>`
* `pub api_registerable: Option<bool>`
* `pub not_api_registerable_reason: Option<String>`
* `pub registration_duration_years: Option<u32>`
* `pub max_registration_years: Option<u32>`
* `pub whois_privacy_supported: Option<bool>`
* `pub requires_validated_address: Option<bool>`
* `pub registrant_only: Option<bool>`
* `pub request_schema: Option<Value>`: A JSON Schema for the registration request.
* `pub registry_requirements: Option<Value>`: The registry's own fields, which differ by TLD.

### `porkbun::email::types::EmailForward`

`pub struct EmailForward`: An email forward.

* `pub address: String`
* `pub forward_to: String`
* `pub created: Option<String>`

### `porkbun::email::types::Usage`

`pub struct Usage`: How many of a limited thing are in use.

* `pub used: Option<u64>`
* `pub max: Option<u64>`

### `porkbun::email::types::EmailForwardList`

`pub struct EmailForwardList`: The email forwards of a domain.

* `pub domain: Option<String>`
* `pub forwards: Vec<EmailForward>`
* `pub limits: Option<Usage>`
* `pub dns_configured: Option<bool>`: Whether the domain's MX records point at Porkbun.

### `porkbun::email::types::EmailForwardOptions`

`pub struct EmailForwardOptions<'a>`: Options for adding an email forward.

* `pub address: &'a str`
* `pub forward_to: &'a str`
* `pub confirm_dns_changes: Option<bool>`: Allows Porkbun to replace existing MX records.

### `porkbun::email::types::RemovedMxRecord`

`pub struct RemovedMxRecord`: An MX record that was removed.

* `pub id: Option<String>`
* `pub content: Option<String>`
* `pub prio: Option<String>`

### `porkbun::email::types::EmailDnsChanges`

`pub struct EmailDnsChanges`: What adding a forward changed in DNS.

* `pub mx_records_removed: Vec<RemovedMxRecord>`
* `pub spf: Option<String>`: "set", "merge", "unchanged" or "unchanged_over_limits".
* `pub spf_before: Option<String>`
* `pub spf_after: Option<String>`

### `porkbun::email::types::EmailForwardAdded`

`pub struct EmailForwardAdded`: The response after adding a forward.

* `pub address: Option<String>`
* `pub forward_to: Option<String>`
* `pub dns_changes: Option<EmailDnsChanges>`
* `pub limits: Option<Usage>`

### `porkbun::email::types::EmailForwardDeleted`

`pub struct EmailForwardDeleted`: The response after deleting a forward.

* `pub address: Option<String>`
* `pub forward_to: Option<String>`
* `pub dns_records_removed: Option<bool>`

### `porkbun::email::types::Mailbox`

`pub struct Mailbox`: A mailbox.

* `pub id: Option<i64>`
* `pub address: Option<String>`: `None` until the mailbox is set up.
* `pub status: Option<String>`: "PENDINGSETUP", "ACTIVE", "SUSPENDED" or "PAUSED".
* `pub trial: Option<bool>`
* `pub expires: Option<String>`
* `pub quota: Option<String>`
* `pub auto_renews: Option<bool>`
* `pub renewal_price: Option<i64>`

### `porkbun::email::types::RecurringPrice`

`pub struct RecurringPrice`: A recurring price.

* `pub amount: Option<i64>`
* `pub formatted: Option<String>`
* `pub interval: Option<String>`

### `porkbun::email::types::MailboxList`

`pub struct MailboxList`: The mailboxes of a domain.

* `pub mailboxes: Vec<Mailbox>`
* `pub price: Option<RecurringPrice>`
* `pub client_settings: Option<Value>`: IMAP and SMTP settings. Porkbun does not document their shape.

### `porkbun::email::types::MailboxSetupOptions`

`pub struct MailboxSetupOptions<'a>`: Options for setting up a paid mailbox. `Debug` hides the password.

* `pub address: &'a str`
* `pub password: Option<&'a str>`: Porkbun makes one up when this is `None`.
* `pub mailbox_id: Option<i64>`
* `pub confirm_dns_changes: Option<bool>`

### `porkbun::email::types::MailboxCreateOptions`

`pub struct MailboxCreateOptions<'a>`: Options for buying a mailbox. `Debug` hides the password.

* `pub address: &'a str`
* `pub password: Option<&'a str>`: Porkbun makes one up when this is `None`.
* `pub cost: i64`: The expected price, which must match.
* `pub payment: Payment<'a>`
* `pub confirm_dns_changes: Option<bool>`

### `porkbun::email::types::MailboxRenewOptions`

`pub struct MailboxRenewOptions<'a>`: Options for renewing a mailbox, named by its ID or its address.

* `pub mailbox_id: Option<i64>`
* `pub address: Option<&'a str>`
* `pub cost: i64`: The expected price, which must match.
* `pub payment: Payment<'a>`

### `porkbun::email::types::MailboxResponse`

`pub struct MailboxResponse`: The response after setting up or buying a mailbox. `Debug` hides the password.

* `pub domain: Option<String>`
* `pub mailbox: Option<Mailbox>`
* `pub password: Option<String>`
* `pub password_generated: Option<bool>`
* `pub dns_changes: Option<Value>`: Porkbun does not document this field's shape.
* `pub client_settings: Option<Value>`: IMAP and SMTP settings. Porkbun does not document their shape.
* `pub order_id: Option<i64>`
* `pub charged: Option<i64>`
* `pub message: Option<String>`

### `porkbun::email::types::MailboxRenewal`

`pub struct MailboxRenewal`: The response after renewing a mailbox.

* `pub mailbox: Option<Mailbox>`
* `pub order_id: Option<i64>`
* `pub charged: Option<i64>`
* `pub message: Option<String>`

### `porkbun::hosting::types::HostingCost`

`pub struct HostingCost`: A price that recurs, in US cents.

* `pub amount: Option<i64>`
* `pub formatted: Option<String>`
* `pub interval: Option<String>`

### `porkbun::hosting::types::HostingPlan`

`pub struct HostingPlan`: A hosting plan on sale.

* `pub product: Option<String>`: "secureStaticHosting", "cloudWordPress" or "managedLinks".
* `pub plan: Option<String>`
* `pub sku: String`
* `pub interval: Option<String>`
* `pub price: i64`: In US cents.
* `pub price_formatted: Option<String>`
* `pub trial_days: Option<u32>`
* `pub name: Option<String>`
* `pub features: Option<Value>`: Porkbun does not document this field's shape.
* `pub product_name: Option<String>`
* `pub display_name: Option<String>`
* `pub best_for: Option<String>`
* `pub features_text: Vec<String>`

### `porkbun::hosting::types::HostingCreateOptions`

`pub struct HostingCreateOptions<'a>`: Options for buying a hosting plan.

* `pub sku: &'a str`: From `Porkbun::hosting_plans`.
* `pub acknowledged_cost: i64`: The plan's price in US cents, which must match.
* `pub agree_to_nameserver_change: Option<bool>`: Allows Porkbun to switch the domain to its own nameservers.
* `pub confirm_dns_changes: Option<bool>`: Allows Porkbun to replace existing DNS records.
* `pub payment: Payment<'a>`

### `porkbun::hosting::types::PurchasedHosting`

`pub struct PurchasedHosting`: A plan that was bought.

* `pub domain: Option<String>`
* `pub product: Option<String>`
* `pub plan: Option<String>`
* `pub server: Option<String>`
* `pub status: Option<String>`: "ACTIVE" or "PENDING".
* `pub trial: Option<bool>`
* `pub trial_ends_at: Option<String>`
* `pub auto_renew: Option<bool>`
* `pub sku: Option<String>`

### `porkbun::hosting::types::HostingPurchase`

`pub struct HostingPurchase`: The response after buying a hosting plan.

* `pub order_id: Option<i64>`
* `pub hosting: Option<PurchasedHosting>`
* `pub charged: Option<i64>`: In US cents.
* `pub cost: Option<HostingCost>`
* `pub message: Option<String>`

### `porkbun::hosting::types::SiteSsl`

`pub struct SiteSsl`: The certificate of a site.

* `pub issued: Option<bool>`
* `pub expires_at: Option<String>`

### `porkbun::hosting::types::SiteStorage`

`pub struct SiteStorage`: The storage a site uses.

* `pub used_bytes: Option<u64>`
* `pub quota_bytes: Option<u64>`
* `pub percent_used: Option<f64>`
* `pub note: Option<String>`

### `porkbun::hosting::types::SearchVisibility`

`pub struct SearchVisibility`: Whether search engines may index a site.

* `pub visible: Option<bool>`
* `pub checked_at: Option<String>`

### `porkbun::hosting::types::SiteOperation`

`pub struct SiteOperation`: A background job of a site.

* `pub id: Option<i64>`
* `pub r#type: Option<String>`: Such as "restore", "factory_reset" or "copy_site".
* `pub target: Option<String>`
* `pub state: Option<String>`: "queued", "running", "done", "failed" or "waiting_for_plan".
* `pub created_at: Option<String>`
* `pub updated_at: Option<String>`
* `pub error: Option<String>`

### `porkbun::hosting::types::StagingSummary`

`pub struct StagingSummary`: The state of a staging site.

* `pub url: Option<String>`
* `pub status: Option<String>`
* `pub operation: Option<String>`
* `pub operation_state: Option<String>`

### `porkbun::hosting::types::WordPressSite`

`pub struct WordPressSite`: The settings of a live WordPress site.

* `pub site_id: Option<i64>`
* `pub php_version: Option<String>`
* `pub available_php_versions: Option<Vec<String>>`
* `pub word_press_version: Option<String>`
* `pub ssl: Option<SiteSsl>`
* `pub storage: Option<SiteStorage>`
* `pub search_visibility: Option<SearchVisibility>`
* `pub staging: Option<StagingSummary>`
* `pub operations: Option<Vec<SiteOperation>>`

### `porkbun::hosting::types::WordPressHosting`

`pub struct WordPressHosting`: The WordPress part of a domain's hosting.

* `pub rest_url: Option<String>`
* `pub admin_url: Option<String>`
* `pub site: Option<WordPressSite>`

### `porkbun::hosting::types::HostingInfo`

`pub struct HostingInfo`: The hosting of a domain.

* `pub domain: Option<String>`
* `pub product: Option<String>`
* `pub status: Option<String>`
* `pub plan: Option<String>`
* `pub server: Option<String>`
* `pub is_trial: Option<bool>`
* `pub auto_renew: Option<bool>`
* `pub expire_date: Option<String>`
* `pub pending_retire: Option<bool>`
* `pub cost: Option<Value>`: Porkbun does not document this field's shape.
* `pub wordpress: Option<WordPressHosting>`

### `porkbun::hosting::types::HostingAutoRenew`

`pub struct HostingAutoRenew`: The response after changing automatic renewal.

* `pub domain: Option<String>`
* `pub product: Option<String>`
* `pub auto_renew: Option<bool>`
* `pub is_trial: Option<bool>`
* `pub expire_date: Option<String>`
* `pub cost: Option<HostingCost>`
* `pub message: Option<String>`

### `porkbun::hosting::types::DeployFile`

`pub struct DeployFile<'a>`: A file to upload. Create one with `DeployFile::text` or `DeployFile::base64`.

* `pub path: &'a str`
* `pub text: Option<&'a str>`
* `pub content: Option<&'a str>`: Encoded as base64.
* `pub fn text(path: &'a str, text: &'a str) -> Self`: A text file.
* `pub fn base64(path: &'a str, content: &'a str) -> Self`: Any other file, encoded as base64.

### `porkbun::hosting::types::SkippedFile`

`pub struct SkippedFile`: A file that was left out.

* `pub path: Option<String>`
* `pub reason: Option<String>`

### `porkbun::hosting::types::DeployResponse`

`pub struct DeployResponse`: The response after uploading files.

* `pub deployed: Vec<String>`
* `pub skipped: Vec<SkippedFile>`

### `porkbun::hosting::types::SiteFile`

`pub struct SiteFile`: A file of a static site.

* `pub path: Option<String>`
* `pub size: Option<u64>`
* `pub text: Option<String>`: Set for a text file.
* `pub content: Option<String>`: Set for any other file, encoded as base64.
* `pub error: Option<String>`: Why the file could not be read.

### `porkbun::hosting::types::DeletedFile`

`pub struct DeletedFile`: The response after deleting a file or directory.

* `pub deleted: Option<String>`
* `pub already_absent: Option<bool>`: Whether the path was already gone.

### `porkbun::hosting::types::CreatedDir`

`pub struct CreatedDir`: The response after creating a directory.

* `pub created: Option<String>`

### `porkbun::hosting::types::WpRequestOptions`

`pub struct WpRequestOptions<'a>`: A call to the WordPress REST API.

* `pub method: Option<&'a str>`: "GET", "POST", "PUT", "PATCH" or "DELETE".
* `pub path: &'a str`: Such as "/wp/v2/pages".
* `pub query: Option<Value>`
* `pub body: Option<Value>`
* `pub embed: Option<bool>`
* `pub as_administrator: Option<bool>`: Needs `acknowledge_full_access`.
* `pub acknowledge_full_access: Option<bool>`

### `porkbun::hosting::types::WpResponse`

`pub struct WpResponse`: The answer of the WordPress REST API.

* `pub http_status: Option<u16>`
* `pub acts_as: Option<String>`: The WordPress user the call ran as.
* `pub data: Option<Value>`: WordPress's own JSON.
* `pub total: Option<u64>`: Set for a list.
* `pub total_pages: Option<u64>`: Set for a list.
* `pub message: Option<String>`

### `porkbun::hosting::types::WpMediaOptions`

`pub struct WpMediaOptions<'a>`: Options for adding a file to the media library. Set `url` or set `data` with `filename`.

* `pub url: Option<&'a str>`
* `pub data: Option<&'a str>`: Encoded as base64.
* `pub filename: Option<&'a str>`
* `pub title: Option<&'a str>`
* `pub alt_text: Option<&'a str>`
* `pub caption: Option<&'a str>`
* `pub post_id: Option<i64>`
* `pub as_administrator: Option<bool>`: Needs `acknowledge_full_access`.
* `pub acknowledge_full_access: Option<bool>`

### `porkbun::hosting::types::WpMedia`

`pub struct WpMedia`: A file in the media library.

* `pub id: i64`
* `pub url: Option<String>`
* `pub mime_type: Option<String>`
* `pub title: Option<String>`
* `pub alt_text: Option<String>`

### `porkbun::hosting::types::WpMediaResponse`

`pub struct WpMediaResponse`: The response after adding a file to the media library.

* `pub media: WpMedia`
* `pub acts_as: Option<String>`
* `pub message: Option<String>`

### `porkbun::hosting::types::WpCredentialOptions`

`pub struct WpCredentialOptions<'a>`: Options for creating WordPress credentials.

* `pub role: Option<&'a str>`: "editor" or "administrator", which needs `acknowledge_full_access`.
* `pub acknowledge_full_access: Option<bool>`
* `pub name: Option<&'a str>`

### `porkbun::hosting::types::WpCredentials`

`pub struct WpCredentials`: New WordPress credentials. The password cannot be read again. `Debug` hides the password and the authorization header.

* `pub username: String`
* `pub application_password: String`
* `pub role: Option<String>`
* `pub name: Option<String>`
* `pub rest_url: Option<String>`
* `pub authorization: Option<String>`: The value of an HTTP `Authorization` header.
* `pub uuid: Option<String>`: Names the password for `Hosting::delete_wp_credentials`.

### `porkbun::hosting::types::WpCredentialInfo`

`pub struct WpCredentialInfo`: A WordPress application password, without the password itself.

* `pub uuid: Option<String>`
* `pub wp_user: Option<String>`
* `pub name: Option<String>`
* `pub details: HashMap<String, Value>`: The fields Porkbun does not document.

### `porkbun::hosting::types::WpRevokeOptions`

`pub struct WpRevokeOptions<'a>`: Options for revoking WordPress credentials. Set `uuid` or `all`.

* `pub uuid: Option<&'a str>`
* `pub all: Option<bool>`
* `pub wp_user: Option<&'a str>`

### `porkbun::hosting::types::WpRevoked`

`pub struct WpRevoked`: The response after revoking WordPress credentials.

* `pub revoked: Option<String>`
* `pub message: Option<String>`

### `porkbun::hosting::types::SiteChange`

`pub struct SiteChange`: The response after a change to a site.

* `pub domain: Option<String>`
* `pub operation: Option<SiteOperation>`: Set when the change runs in the background.
* `pub message: Option<String>`

### `porkbun::hosting::types::BackupListOptions`

`pub struct BackupListOptions<'a>`: Filters for listing backups.

* `pub staging: Option<bool>`
* `pub limit: Option<u32>`
* `pub r#type: Option<&'a str>`: "files" or "database".

### `porkbun::hosting::types::Backup`

`pub struct Backup`: A backup.

* `pub id: String`
* `pub r#type: Option<String>`: "files" or "database".
* `pub on_demand: Option<bool>`
* `pub created_at: Option<String>`
* `pub bytes: Option<u64>`

### `porkbun::hosting::types::BackupList`

`pub struct BackupList`: The backups of a site, newest first.

* `pub target: Option<String>`: "live" or "staging".
* `pub backups: Vec<Backup>`
* `pub count: Option<u64>`
* `pub total: Option<u64>`
* `pub retention: Option<String>`
* `pub message: Option<String>`

### `porkbun::hosting::types::BackupPair`

`pub struct BackupPair<'a>`: A files backup and a database backup, by `Backup::id`.

* `pub fs_id: &'a str`
* `pub db_id: &'a str`

### `porkbun::hosting::types::StagingSource`

`pub struct StagingSource`: The backups a staging site was built from.

* `pub files: Option<String>`
* `pub database: Option<String>`

### `porkbun::hosting::types::PasswordProtection`

`pub struct PasswordProtection`: The password page of a staging site. `Debug` hides the password.

* `pub enabled: Option<bool>`
* `pub password: Option<String>`

### `porkbun::hosting::types::OutboundGuard`

`pub struct OutboundGuard`: What a staging site may send out.

* `pub guard_installed: Option<bool>`
* `pub block_email: Option<bool>`
* `pub block_api_requests: Option<bool>`

### `porkbun::hosting::types::StagingSite`

`pub struct StagingSite`: A staging site.

* `pub url: Option<String>`
* `pub status: Option<String>`
* `pub operation: Option<String>`
* `pub operation_state: Option<String>`
* `pub built_from_backup: Option<StagingSource>`
* `pub password_protection: Option<PasswordProtection>`
* `pub outbound: Option<OutboundGuard>`
* `pub environment: Option<String>`
* `pub ssl: Option<SiteSsl>`
* `pub created_at: Option<String>`

### `porkbun::hosting::types::StagingGateOptions`

`pub struct StagingGateOptions<'a>`: Options for the password page of a staging site. Unset fields keep their value. `Debug` hides the password.

* `pub enabled: Option<bool>`
* `pub password: Option<&'a str>`: From 4 to 64 characters.

### `porkbun::hosting::types::StagingGuardOptions`

`pub struct StagingGuardOptions`: Options for what a staging site may send out. Unset fields keep their value.

* `pub block_email: Option<bool>`
* `pub block_api_requests: Option<bool>`

### `porkbun::hosting::types::ManifestArtifact`

`pub struct ManifestArtifact<'a>`: A file for a manifest to list.

* `pub path: &'a str`
* `pub name: Option<&'a str>`
* `pub r#type: Option<&'a str>`
* `pub format: Option<&'a str>`
* `pub schema: Option<&'a str>`
* `pub source: Option<&'a str>`
* `pub updated: Option<&'a str>`
* `pub id: Option<&'a str>`
* `pub description: Option<&'a str>`
* `pub ttl: Option<i64>`

### `porkbun::hosting::types::ManifestOptions`

`pub struct ManifestOptions<'a>`: Options for building a manifest. `entity`, `policy` and `endpoints` go into the manifest unchanged.

* `pub artifacts: Vec<ManifestArtifact<'a>>`
* `pub entity: Option<Value>`
* `pub policy: Option<Value>`
* `pub endpoints: Option<Vec<Value>>`
* `pub notes: Option<&'a str>`
* `pub mark_artifacts: Option<bool>`: Writes a pointer to the manifest into each file.

### `porkbun::hosting::types::ManifestSigning`

`pub struct ManifestSigning`: How to sign a manifest.

* `pub alg: Option<String>`
* `pub key_type: Option<String>`
* `pub fingerprint: Option<String>`
* `pub valid_to: Option<String>`

### `porkbun::hosting::types::UnsignedManifest`

`pub struct UnsignedManifest`: A manifest that has to be signed.

* `pub domain: Option<String>`
* `pub ans_name: Option<String>`
* `pub manifest_id: String`: Names the manifest for `Hosting::publish_manifest`. Valid for 30 minutes.
* `pub manifest: Option<Value>`
* `pub manifest_path: Option<String>`
* `pub signing_input: String`: The bytes to sign.
* `pub sign_with: Option<ManifestSigning>`
* `pub how_to_sign: Option<String>`
* `pub note: Option<String>`
* `pub marked_artifacts: Vec<String>`
* `pub unmarked_artifacts: Vec<SkippedFile>`

### `porkbun::hosting::types::ManifestPublishOptions`

`pub struct ManifestPublishOptions<'a>`: Options for publishing a signed manifest.

* `pub signature: &'a str`: The ES256 signature as 64 bytes of r and s in base64url, not DER.
* `pub manifest_id: Option<&'a str>`
* `pub artifacts: Option<Vec<ManifestArtifact<'a>>>`
* `pub entity: Option<Value>`
* `pub policy: Option<Value>`
* `pub endpoints: Option<Vec<Value>>`
* `pub notes: Option<&'a str>`

### `porkbun::hosting::types::PublishedManifest`

`pub struct PublishedManifest`: The response after publishing a manifest.

* `pub domain: Option<String>`
* `pub ans_name: Option<String>`
* `pub manifest_url: Option<String>`
* `pub verify_url: Option<String>`
* `pub collections: Vec<Value>`: Porkbun does not document the shape of an entry.
* `pub note: Option<String>`
* `pub manifest_sha256: Option<String>`

### `porkbun::link_in_bio::types::PagePlan`

`pub struct PagePlan`: The plan of a page. The price is in US cents.

* `pub sku: Option<String>`
* `pub name: Option<String>`
* `pub free: Option<bool>`
* `pub price: Option<i64>`
* `pub interval: Option<String>`

### `porkbun::link_in_bio::types::PageFeatures`

`pub struct PageFeatures`: What the plan of a page allows.

* `pub max_links: Option<u32>`
* `pub scheduling: Option<bool>`
* `pub animation: Option<bool>`
* `pub passcode_protection: Option<bool>`
* `pub analytics_ids: Option<bool>`
* `pub utm_parameters: Option<bool>`
* `pub mailing_list: Option<bool>`

### `porkbun::link_in_bio::types::PageProfile`

`pub struct PageProfile`: The heading of a page.

* `pub title: Option<String>`
* `pub bio: Option<String>`
* `pub avatar_url: Option<String>`

### `porkbun::link_in_bio::types::LinkProtection`

`pub struct LinkProtection`: What a visitor has to pass before a link opens. `Debug` hides the value.

* `pub r#type: String`: "code", "birthday" or "sensitive".
* `pub value: Option<String>`
* `pub explanation: Option<String>`

### `porkbun::link_in_bio::types::PageLink`

`pub struct PageLink`: A link of a page.

* `pub id: i64`
* `pub r#type: String`: "link", "featured" or "category".
* `pub title: String`
* `pub url: Option<String>`
* `pub enabled: Option<bool>`
* `pub position: Option<i64>`
* `pub start_date: Option<String>`
* `pub end_date: Option<String>`
* `pub animation: Option<String>`: "pulse", "bounce" or "shake".
* `pub protection: Option<LinkProtection>`
* `pub image_url: Option<String>`

### `porkbun::link_in_bio::types::PageSocials`

`pub struct PageSocials`: The social icons of a page.

* `pub location: Option<String>`: "top" or "bottom".
* `pub email: Option<String>`
* `pub instagram: Option<String>`
* `pub facebook: Option<String>`
* `pub tiktok: Option<String>`
* `pub youtube: Option<String>`
* `pub twitter: Option<String>`
* `pub linkedin: Option<String>`

### `porkbun::link_in_bio::types::PageAppearance`

`pub struct PageAppearance`: The look of a page. An unset field uses the default.

* `pub preset: Option<String>`
* `pub font_family: Option<String>`
* `pub button_style: Option<String>`
* `pub radius: Option<i64>`
* `pub page_background_mode: Option<String>`
* `pub text_align: Option<String>`
* `pub page_background_color: Option<String>`
* `pub page_background_color2: Option<String>`
* `pub page_color: Option<String>`
* `pub box_background_color: Option<String>`
* `pub border_color: Option<String>`

### `porkbun::link_in_bio::types::PageAnalytics`

`pub struct PageAnalytics`: The tracking IDs and UTM parameters of a page.

* `pub google_analytics_id: Option<String>`
* `pub facebook_pixel_id: Option<String>`
* `pub twitter_pixel_id: Option<String>`
* `pub tik_tok_pixel_id: Option<String>`
* `pub utm_source: Option<String>`
* `pub utm_medium: Option<String>`

### `porkbun::link_in_bio::types::PageMailingList`

`pub struct PageMailingList`: The mailing list form of a page.

* `pub enabled: Option<bool>`
* `pub provider: Option<String>`

### `porkbun::link_in_bio::types::PageSettings`

`pub struct PageSettings`: The settings of a page.

* `pub sensitive_content: Option<String>`: "generic", "18", "21" or "25".
* `pub analytics: Option<PageAnalytics>`
* `pub mailing_list: Option<PageMailingList>`

### `porkbun::link_in_bio::types::LinkInBioPage`

`pub struct LinkInBioPage`: A Link in Bio page.

* `pub domain: String`
* `pub url: Option<String>`
* `pub delivery: Option<String>`: "domain" or "l.ink".
* `pub plan: Option<PagePlan>`
* `pub status: Option<String>`
* `pub is_trial: Option<bool>`
* `pub expire_date: Option<String>`
* `pub features: Option<PageFeatures>`
* `pub link_count: Option<u32>`
* `pub profile: Option<PageProfile>`
* `pub links: Vec<PageLink>`: In display order.
* `pub socials: Option<PageSocials>`
* `pub appearance: Option<PageAppearance>`
* `pub settings: Option<PageSettings>`
* `pub editor_url: Option<String>`

### `porkbun::link_in_bio::types::LinkResponse`

`pub struct LinkResponse`: The response after adding or changing a link.

* `pub link: PageLink`
* `pub page: LinkInBioPage`

### `porkbun::link_in_bio::types::ProfileOptions`

`pub struct ProfileOptions<'a>`: Options for changing the heading of a page. Unset fields keep their value.

* `pub title: Option<&'a str>`: Empty text removes the title.
* `pub bio: Option<&'a str>`: Empty text removes the bio.
* `pub avatar: Option<Option<&'a str>>`: A base64-encoded JPEG or PNG. `Some(None)` removes the avatar.

### `porkbun::link_in_bio::types::LinkProtectionOptions`

`pub struct LinkProtectionOptions<'a>`: What a visitor has to pass before a link opens. `Debug` hides the value.

* `pub r#type: &'a str`: "code", "birthday" or "sensitive".
* `pub value: Option<&'a str>`
* `pub explanation: Option<&'a str>`

### `porkbun::link_in_bio::types::LinkOptions`

`pub struct LinkOptions<'a>`: The fields of a link. `add_link` needs a title. `Some(None)` clears a field when editing.

* `pub r#type: Option<&'a str>`: "link", "featured" or "category".
* `pub title: Option<&'a str>`
* `pub url: Option<&'a str>`
* `pub enabled: Option<bool>`
* `pub start_date: Option<Option<&'a str>>`: Needs a paid plan.
* `pub end_date: Option<Option<&'a str>>`: Needs a paid plan.
* `pub animation: Option<Option<&'a str>>`: "pulse", "bounce" or "shake". Needs a paid plan.
* `pub protection: Option<Option<LinkProtectionOptions<'a>>>`: Needs a paid plan.

### `porkbun::link_in_bio::types::AppearanceOptions`

`pub struct AppearanceOptions<'a>`: Options for changing the look of a page. Unset fields keep their value and `Some(None)` resets one to the default.

* `pub preset: Option<Option<&'a str>>`: "classic", "ocean", "midnight", "paper", "forest" or "sunset".
* `pub font_family: Option<Option<&'a str>>`: "inter", "poppins", "lora", "mono" or "serif".
* `pub button_style: Option<Option<&'a str>>`: "classic", "pill", "floating" or "hardShadow".
* `pub radius: Option<Option<i64>>`
* `pub page_background_mode: Option<Option<&'a str>>`: "solid" or "gradient".
* `pub text_align: Option<Option<&'a str>>`: "left", "center" or "right".
* `pub page_background_color: Option<Option<&'a str>>`
* `pub page_background_color2: Option<Option<&'a str>>`
* `pub page_color: Option<Option<&'a str>>`
* `pub box_background_color: Option<Option<&'a str>>`
* `pub border_color: Option<Option<&'a str>>`

### `porkbun::link_in_bio::types::PageSettingsOptions`

`pub struct PageSettingsOptions<'a>`: Options for changing the settings of a page. Unset fields keep their value.

* `pub sensitive_content: Option<Option<&'a str>>`: "generic", "18", "21" or "25". `Some(None)` turns the warning off.
* `pub analytics: Option<HashMap<&'a str, &'a str>>`: Keyed by the wire names of `PageAnalytics`, such as "utmSource". Empty text removes one. Needs a paid plan.

### `porkbun::market::types::ListingOptions`

`pub struct ListingOptions<'a>`: Filters for marketplace listings.

* `pub start: Option<u64>`
* `pub limit: Option<u64>`
* `pub query: Option<&'a str>`
* `pub tlds: Option<Vec<&'a str>>`
* `pub sld_length_min: Option<u32>`
* `pub sld_length_max: Option<u32>`
* `pub sort_name: Option<&'a str>`: "domain", "tld", "price" or "sld_length".
* `pub sort_direction: Option<&'a str>`: "asc" or "desc".

### `porkbun::market::types::Listing`

`pub struct Listing`: A marketplace listing.

* `pub domain: String`
* `pub tld: Option<String>`
* `pub create_date: Option<String>`
* `pub sld_length: Option<u32>`
* `pub price: Option<f64>`: In US dollars.

### `porkbun::market::types::ListingResponse`

`pub struct ListingResponse`: One page of marketplace listings.

* `pub count: Option<u64>`
* `pub filtered: Option<bool>`
* `pub domains: Vec<Listing>`

### `porkbun::market::types::AftermarketOptions`

`pub struct AftermarketOptions<'a>`: Filters for the aftermarket.

* `pub query: &'a str`
* `pub tld: Option<&'a str>`
* `pub sale_type: Option<&'a str>`: "buy_now", "make_offer" or "auction".
* `pub price_min: Option<i64>`
* `pub price_max: Option<i64>`
* `pub limit: Option<u64>`

### `porkbun::market::types::AftermarketListing`

`pub struct AftermarketListing`: An aftermarket listing.

* `pub domain: String`
* `pub tld: Option<String>`
* `pub price: Option<i64>`
* `pub price_display: Option<String>`
* `pub price_meaning: Option<String>`: "buy_now_price", "minimum_offer" or "current_bid".
* `pub sale_type: Option<String>`
* `pub source: Option<String>`
* `pub fast_transfer: Option<bool>`
* `pub buy_url: Option<String>`

### `porkbun::market::types::AftermarketResponse`

`pub struct AftermarketResponse`: The result of an aftermarket search.

* `pub exact_match: Option<AftermarketListing>`
* `pub listings: Vec<AftermarketListing>`
* `pub count: Option<u64>`
* `pub total: Option<u64>`
* `pub sources_unavailable: Vec<String>`
* `pub note: Option<String>`

### `porkbun::market::types::CloseoutOptions`

`pub struct CloseoutOptions<'a>`: Filters for closeouts.

* `pub query: Option<&'a str>`
* `pub tld: Option<&'a str>`
* `pub name_length: Option<u32>`
* `pub age_min: Option<u32>`
* `pub age_max: Option<u32>`
* `pub price_min: Option<i64>`
* `pub price_max: Option<i64>`
* `pub sort_name: Option<&'a str>`
* `pub sort_direction: Option<&'a str>`
* `pub start: Option<u64>`
* `pub limit: Option<u64>`

### `porkbun::market::types::Closeout`

`pub struct Closeout`: An expired domain on closeout.

* `pub closeout_id: Option<i64>`
* `pub domain: String`
* `pub tld: Option<String>`
* `pub price: Option<i64>`
* `pub provider_renewal_price: Option<i64>`
* `pub renewal_price: Option<i64>`
* `pub total_price: Option<i64>`
* `pub local_domain: Option<bool>`
* `pub age: Option<i64>`: In years.
* `pub registration_date: Option<String>`
* `pub end_time: Option<String>`
* `pub name_length: Option<u32>`
* `pub is_idn: Option<bool>`
* `pub estibot_appraisal: Option<i64>`
* `pub monthly_visitors: Option<i64>`
* `pub inbound_links: Option<i64>`
* `pub expired_revenue: Option<i64>`
* `pub other_tld_count: Option<i64>`

### `porkbun::market::types::CloseoutResponse`

`pub struct CloseoutResponse`: One page of closeouts.

* `pub count: Option<u64>`
* `pub total_available: Option<u64>`
* `pub start: Option<u64>`
* `pub limit: Option<u64>`
* `pub closeouts: Vec<Closeout>`

### `porkbun::market::types::CloseoutBuyOptions`

`pub struct CloseoutBuyOptions<'a>`: Options for buying a closeout.

* `pub cost: i64`: The expected total price, which must match.
* `pub payment: Payment<'a>`

### `porkbun::market::types::CloseoutPurchase`

`pub struct CloseoutPurchase`: The response after buying a closeout.

* `pub domain: Option<String>`
* `pub order_id: Option<i64>`
* `pub closeout_id: Option<i64>`
* `pub closeout_price: Option<i64>`
* `pub renewal_price: Option<i64>`
* `pub total_price: Option<i64>`
* `pub message: Option<String>`

### `porkbun::mock::types::MockEndpoint`

`pub struct MockEndpoint`: An endpoint of the mock server.

* `pub method: String`
* `pub path: String`
* `pub summary: Option<String>`
* `pub mock_url: Option<String>`

### `porkbun::sandbox::types::SandboxTopup`

`pub struct SandboxTopup`: The response after a sandbox top-up.

* `pub granted: Option<i64>`
* `pub balance: Option<i64>`
* `pub display: Option<String>`

### `porkbun::sandbox::types::SandboxReset`

`pub struct SandboxReset`: The response after a sandbox reset.

* `pub domains_cleared: Option<u64>`
* `pub balance: Option<i64>`
* `pub message: Option<String>`

### `porkbun::sandbox::types::SandboxWebhook`

`pub struct SandboxWebhook`: The response after sending a sandbox event.

* `pub event: Option<String>`
* `pub data: Option<Value>`: The event's own data, whose shape depends on the event.
* `pub endpoints_registered: Option<u64>`
* `pub message: Option<String>`

### `porkbun::ssl::types::SslBundleResponse`

`pub struct SslBundleResponse`: The response containing the SSL certificate bundle for a domain. Each field contains the respective part of the bundle in PEM format. `Debug` hides the private key.

* `pub status: String`
* `pub certificatechain: String`
* `pub privatekey: String`
* `pub publickey: String`

### `porkbun::webhooks::types::WebhookEndpoint`

`pub struct WebhookEndpoint`: A webhook endpoint. `Debug` hides the signing secret.

* `pub id: i64`
* `pub url: String`
* `pub secret: Option<String>`
* `pub events: Vec<String>`
* `pub status: Option<String>`: "ACTIVE" or "DISABLED".
* `pub consecutive_failures: Option<u32>`
* `pub last_success_date: Option<String>`
* `pub last_failure_date: Option<String>`
* `pub last_error: Option<String>`
* `pub create_date: Option<String>`

### `porkbun::webhooks::types::WebhookUpdateOptions`

`pub struct WebhookUpdateOptions<'a>`: Options for changing a webhook endpoint. Unset fields keep their value.

* `pub id: i64`
* `pub url: Option<&'a str>`
* `pub events: Option<Vec<&'a str>>`
* `pub status: Option<&'a str>`: "ACTIVE" or "DISABLED".

### `porkbun::webhooks::types::WebhookTest`

`pub struct WebhookTest`: The response after sending a test event.

* `pub event_id: Option<String>`
* `pub message: Option<String>`

### `porkbun::webhooks::types::DeliveryOptions`

`pub struct DeliveryOptions<'a>`: Filters for listing deliveries.

* `pub endpoint_id: Option<i64>`
* `pub status: Option<&'a str>`: "PENDING", "PROCESSING", "DELIVERED" or "FAILED".
* `pub start: Option<u64>`
* `pub limit: Option<u64>`

### `porkbun::webhooks::types::WebhookDelivery`

`pub struct WebhookDelivery`: One attempt to deliver an event.

* `pub id: i64`
* `pub endpoint_id: Option<i64>`
* `pub event_type: Option<String>`
* `pub event_id: Option<String>`
* `pub status: Option<String>`
* `pub attempts: Option<u32>`
* `pub max_attempts: Option<u32>`
* `pub http_status: Option<u16>`
* `pub last_error: Option<String>`
* `pub next_attempt_at: Option<String>`
* `pub create_date: Option<String>`
* `pub delivered_date: Option<String>`
* `pub payload: Option<Value>`: The body that was sent, whose shape depends on the event.

### `porkbun::webhooks::types::DeliveryListResponse`

`pub struct DeliveryListResponse`: One page of deliveries.

* `pub deliveries: Vec<WebhookDelivery>`
* `pub total: Option<u64>`
* `pub start: Option<u64>`
* `pub limit: Option<u64>`

## 4. Name.com Client

Requires the `name-com` feature, which is on by default.

### `name_com::NameDotCom`

The client for the Name.com Core API. It holds the credentials and an HTTP client. `Debug` hides the credentials.

* `pub const PRODUCTION_HOST: &'static str = "https://api.name.com"`: The production API host.
* `pub const DEVELOPMENT_HOST: &'static str = "https://api.dev.name.com"`: The development/testing API host.
* `pub fn new(username: String, token: String) -> Self`: Creates a new Name.com client for the production environment.
  * `username: String`: Your Name.com account username.
  * `token: String`: Your Name.com API token.
* `pub fn new_dev(username: String, token: String) -> Self`: A convenience function that creates a new Name.com client for the development environment (`api.dev.name.com`).
  * `username: String`: Your Name.com account username.
  * `token: String`: Your Name.com API token.
* `pub fn with_host(host: String, username: String, token: String) -> Self`: Creates a new Name.com client for a custom environment.
  * `host: String`: The base URL for the API server (e.g., `NameDotCom::PRODUCTION_HOST`).
  * `username: String`: Your Name.com account username.
  * `token: String`: Your Name.com API token.
* `pub async fn hello(&self) -> Result<Hello>`: A simple endpoint to test connectivity to the Name.com API server and confirm authentication is working.
* `pub fn with_timeout(&self, timeout: Duration) -> Self`: Returns a client that gives up on a call after `timeout`, response included. The default is 2 minutes. A write that times out may still have been carried out.
* `pub fn domains<'a>(&'a self) -> DomainsClient<'a>`: Returns a client for performing general domain actions, such as listing all domains or checking availability.
* `pub fn dns<'a>(&'a self, domain_name: &'a str) -> DnsClient<'a>`: Returns a client for managing DNS and DNSSEC records for a specific domain.
  * `domain_name: &'a str`: The domain name to operate on (e.g., "example.org").
* `pub fn url_forwarding<'a>(&'a self, domain_name: &'a str) -> UrlForwardingClient<'a>`: Returns a client for managing URL Forwarding for a specific domain.
  * `domain_name: &'a str`: The domain name to operate on.
* `pub fn vanity_ns<'a>(&'a self, domain_name: &'a str) -> VanityNameserverClient<'a>`: Returns a client for managing Vanity Nameservers for a specific domain.
  * `domain_name: &'a str`: The domain name to operate on.
* `pub fn account<'a>(&'a self) -> AccountClient<'a>`: Returns a client for the account balance and sub-accounts.
* `pub fn contact_verification<'a>(&'a self) -> ContactVerificationClient<'a>`: Returns a client for contacts waiting for verification.
* `pub fn domain_info<'a>(&'a self) -> DomainInfoClient<'a>`: Returns a client for TLD requirements and trademark claims.
* `pub fn email_forwarding<'a>(&'a self, domain_name: &'a str) -> EmailForwardingClient<'a>`: Returns a client for the email forwards of a domain.
* `pub fn notifications<'a>(&'a self) -> NotificationsClient<'a>`: Returns a client for webhook subscriptions.
* `pub fn orders<'a>(&'a self) -> OrdersClient<'a>`: Returns a client for orders and refunds.
* `pub fn pricing<'a>(&'a self) -> PricingClient<'a>`: Returns a client for TLD prices and the premium domain list.
* `pub fn transfers<'a>(&'a self) -> TransfersClient<'a>`: Returns a client for transfers.

## 5. Name.com Sub-Clients

### `name_com::account::AccountClient`

Provides access to the account itself. Created via `NameDotCom::account()`.

* `pub async fn balance(&self) -> Result<f64>`: Retrieves the account credit balance in US dollars.
* `pub async fn create(&self, account: &CreateAccountPayload<'_>, accept_tos: bool, accept_api_tos: bool) -> Result<CreateAccountResponse>`: Creates a sub-account under a reseller account.
  * `account` - The new account's details.
  * `accept_tos` - Whether the customer accepts the name.com terms of service.
  * `accept_api_tos` - Whether the customer accepts the name.com API terms of service.

### `name_com::contact_verification::ContactVerificationClient`

Provides access to ICANN contact verification. Created via `NameDotCom::contact_verification()`.

* `pub async fn list_unverified(&self) -> Result<Vec<UnverifiedContact>>`: Retrieves every contact waiting for verification. This method handles pagination internally.
* `pub async fn verify(&self, verification_id: i64, idempotency_key: Option<&str>) -> Result<()>`: Marks a contact as verified. Only approved reseller accounts may call this.
* `pub async fn resend_email(&self, verification_id: i64, idempotency_key: Option<&str>) -> Result<ContactVerificationResend>`: Sends the verification email again.

### `name_com::dns::DnsClient`

Provides access to DNS and DNSSEC functionality for a specific domain. Created via `NameCom::dns("example.org")`.

* `pub async fn list_records(&self) -> Result<Vec<DnsRecord>>`: Retrieves a list of all DNS records for the domain. This method handles pagination internally.
* `pub async fn get_record(&self, record_id: i32) -> Result<DnsRecord>`: Retrieves a single DNS record by its ID.
* `pub async fn create_record(&self, payload: DnsRecordPayload<'_>) -> Result<DnsRecord>`: Creates a new DNS record using the provided payload.
* `pub async fn update_record(&self, record_id: i32, payload: DnsRecordPayload<'_>) -> Result<DnsRecord>`: Updates an existing DNS record using the `PUT` method.
* `pub async fn delete_record(&self, record_id: i32) -> Result<()>`: Deletes a DNS record by its ID.
* `pub async fn list_dnssec(&self) -> Result<Vec<DnssecRecord>>`: Retrieves a list of all DNSSEC records for the domain.
* `pub async fn get_dnssec(&self, digest: &str) -> Result<DnssecRecord>`: Retrieves a single DNSSEC record by its digest.
* `pub async fn create_dnssec(&self, payload: DnssecCreatePayload<'_>) -> Result<DnssecRecord>`: Creates a new DNSSEC record for the domain.
* `pub async fn delete_dnssec(&self, digest: &str) -> Result<()>`: Deletes a DNSSEC record from the domain by its digest.

### `name_com::domain::DomainsClient`

Provides access to domain-related functionality not specific to one domain.

* `pub async fn list(&self) -> Result<Vec<Domain>>`: Retrieves a list of all domains in your account. This method handles pagination internally.
* `pub async fn list_with(&self, options: &ListDomainsOptions<'_>) -> Result<Vec<Domain>>`: Retrieves every domain that matches `options`. This method handles pagination internally.
* `pub async fn check_availability(&self, domain_names: &[&str]) -> Result<Vec<AvailabilityResult>>`: Checks the availability of a list of domain names.
* `pub async fn check_availability_for(&self, domain_names: &[&str], purchase_type: Option<&str>) -> Result<Vec<AvailabilityResult>>`: Checks the availability of at most 50 domain names for one purchase type, such as "registration" or "backorder".
* `pub async fn search(&self, payload: &SearchPayload<'_>) -> Result<Vec<AvailabilityResult>>`: Searches for domain suggestions from a keyword.
* `pub async fn zone_check(&self, domain_names: &[&str]) -> Result<ZoneCheckResponse>`: Checks names against cached zone files. It is faster than `check_availability` and less certain.
* `pub async fn create(&self, domain_name: &str) -> Result<CreateDomainResponse>`: Registers a new domain. In the dev environment, this only simulates the registration.
* `pub async fn create_with(&self, request: &CreateDomainRequest<'_>, idempotency_key: Option<&str>) -> Result<CreateDomainResponse>`: Registers a new domain with contacts, a term, TLD requirements or a premium price.
  * `idempotency_key` - A unique string. A retry with the same key does not buy the domain twice.
* `pub fn domain(&self, domain_name: &'a str) -> DomainClient<'a>`: Returns a client for operating on a single, specific domain.

### `name_com::domain::DomainClient`

Provides access to functionality for a specific domain.

* `pub async fn pricing(&self, years: Option<i32>) -> Result<DomainPricing>`: Retrieves the prices of the domain for a term of `years`.
* `pub async fn renew(&self, payload: &PurchasePayload) -> Result<PurchaseResponse>`: Renews the domain.
* `pub async fn purchase_privacy(&self, payload: &PurchasePayload, idempotency_key: Option<&str>) -> Result<PurchaseResponse>`: Buys or renews WHOIS privacy.
* `pub async fn set_contacts(&self, contacts: &Contacts) -> Result<Domain>`: Replaces the domain's contacts.
* `pub async fn get(&self) -> Result<Domain>`: Retrieves the details for this specific domain.
* `pub async fn update(&self, payload: UpdateDomainPayload) -> Result<Domain>`: Updates the autorenew, privacy or lock status for the domain using the `PATCH` method.
* `pub async fn get_auth_code(&self) -> Result<String>`: Retrieves the transfer authorization code (EPP code) for a domain.
* `pub async fn set_nameservers(&self, nameservers: &[&str]) -> Result<Domain>`: Sets the nameservers for the domain.

### `name_com::domain_info::DomainInfoClient`

Provides access to TLD registration requirements and trademark claims. Created via `NameDotCom::domain_info()`.

* `pub async fn requirements(&self, tld: &str) -> Result<TldRequirements>`: Retrieves what a TLD supports and what it requires to register a domain.
* `pub async fn requirements_schema(&self, tld: &str) -> Result<serde_json::Value>`: Retrieves a TLD's registration requirements as a JSON Schema (Draft 7) document.
* `pub async fn claims(&self, domain_name: &str, purchase_type: Option<&str>) -> Result<DomainClaims>`: Checks a domain for trademark claims.
  * `domain_name` - The domain to check.
  * `purchase_type` - "registration", "landrush_eap", "landrush_auction_a" or "landrush_reserve_a".

### `name_com::email_forwarding::EmailForwardingClient`

Provides access to email forwarding for a specific domain. Created via `NameDotCom::email_forwarding("example.org")`.

* `pub async fn list(&self) -> Result<Vec<EmailForwarding>>`: Retrieves every email forwarding rule for the domain. This method handles pagination internally.
* `pub async fn get(&self, email_box: &str) -> Result<EmailForwarding>`: Retrieves one rule.
  * `email_box` - The part before the `@`, such as "info".
* `pub async fn create(&self, email_box: &str, email_to: &str) -> Result<EmailForwarding>`: Creates a rule. The first one on a domain may change its MX records.
* `pub async fn update(&self, email_box: &str, email_to: &str) -> Result<EmailForwarding>`: Changes where a rule forwards to.
* `pub async fn delete(&self, email_box: &str) -> Result<()>`: Deletes a rule.

### `name_com::notifications::NotificationsClient`

Provides access to webhook subscriptions. Created via `NameDotCom::notifications()`.

* `pub async fn list(&self) -> Result<Vec<Subscription>>`: Retrieves every webhook subscription on the account.
* `pub async fn subscribe(&self, event_name: &str, url: &str, active: bool) -> Result<Subscription>`: Subscribes a URL to an event.
  * `event_name` - Such as "domain.transfer.status_change". `WebhookEvent` lists them.
  * `url` - Where name.com sends the event.
  * `active` - Whether to start sending at once.
* `pub async fn update(&self, id: i32, payload: SubscriptionUpdatePayload<'_>) -> Result<Subscription>`: Changes a subscription's URL or whether it is active.
* `pub async fn delete(&self, id: i32) -> Result<()>`: Deletes a subscription.

### `name_com::orders::OrdersClient`

Provides access to orders and refunds. Created via `NameDotCom::orders()`.

* `pub async fn list(&self, options: &ListOrdersOptions<'_>) -> Result<Vec<Order>>`: Retrieves every order that matches `options`. This method handles pagination internally.
* `pub async fn get(&self, order_id: i32) -> Result<Order>`: Retrieves one order.
* `pub async fn refund(&self, order_id: i32, order_item_ids: &[i32], idempotency_key: Option<&str>) -> Result<RefundResponse>`: Deletes the domains or products of the given order items and refunds them. Only items still in their Add Grace Period are eligible.

### `name_com::pricing::PricingClient`

Provides access to TLD prices and the premium domain list. Created via `NameDotCom::pricing()`.

* `pub async fn tlds(&self, tlds: &[&str], duration: Option<i32>) -> Result<Vec<TldPrice>>`: Retrieves prices in US dollars, for every supported TLD when `tlds` is empty. This method handles pagination internally.
  * `tlds` - At most 25 TLDs, in ASCII form such as "xn--9dbq2a".
  * `duration` - The registration length in years.
* `pub async fn premium_domains(&self) -> Result<PremiumDomainsDownload>`: Retrieves a temporary link to the list of premium domains.

### `name_com::transfers::TransfersClient`

Provides access to domain transfers. Created via `NameDotCom::transfers()`.

* `pub async fn list(&self) -> Result<Vec<Transfer>>`: Retrieves every transfer into the account. This method handles pagination internally.
* `pub async fn get(&self, domain_name: &str) -> Result<Transfer>`: Retrieves the state of one transfer.
* `pub async fn create(&self, payload: &CreateTransferPayload<'_>) -> Result<CreateTransferResponse>`: Starts a transfer from another registrar.
* `pub async fn cancel(&self, domain_name: &str) -> Result<Transfer>`: Cancels a transfer from another registrar.
* `pub async fn cancel_outbound(&self, domain_name: &str) -> Result<CancelTransferOutResponse>`: Cancels a transfer to another registrar.
* `pub async fn create_internal(&self, payload: &InternalTransferPayload<'_>) -> Result<Domain>`: Moves a domain here from another name.com account.
* `pub async fn eligibility(&self, domain_name: &str) -> Result<TransferEligibility>`: Checks whether a domain is at name.com and can be moved between name.com accounts.

### `name_com::url_forwarding::UrlForwardingClient`

Provides access to URL Forwarding functionality for a specific domain. Created via `NameCom::url_forwarding("example.org")`.

* `pub async fn list(&self) -> Result<Vec<UrlForwardingRecord>>`: Retrieves a list of all URL forwarding records for the domain. This method handles pagination internally.
* `pub async fn get(&self, host: &str) -> Result<UrlForwardingRecord>`: Retrieves a single URL forwarding record by its host. The `host` should be the full hostname (e.g., "www.example.org").
  * `host` - The full hostname for the forwarding rule (e.g., "www.example.org").
* `pub async fn create(&self, payload: UrlForwardingCreatePayload<'_>) -> Result<UrlForwardingRecord>`: Creates a new URL forwarding record.
* `pub async fn update(&self, host: &str, payload: UrlForwardingUpdatePayload<'_>) -> Result<UrlForwardingRecord>`: Updates an existing URL forwarding record. The `host` should be the full hostname.
  * `host` - The full hostname of the rule to update (e.g., "www.example.org").
  * `payload` - A struct with the new forwarding details.
* `pub async fn delete(&self, host: &str) -> Result<()>`: Deletes a URL forwarding record by its host. The `host` should be the full hostname.
  * `host` - The full hostname of the rule to delete (e.g., "www.example.org").
* `pub async fn list_by_domain(&self) -> Result<Vec<UrlForwardingRecord>>`: Retrieves every record with its ID, from the endpoint that replaces the one `list` uses. This method handles pagination internally.
* `pub async fn get_by_id(&self, id: i32) -> Result<UrlForwardingRecord>`: Retrieves a record by its ID.
* `pub async fn update_by_id(&self, id: i32, payload: UrlForwardingPatchPayload<'_>) -> Result<UrlForwardingRecord>`: Updates a record by its ID.
* `pub async fn delete_by_id(&self, id: i32) -> Result<()>`: Deletes a record by its ID.

### `name_com::vanity_ns::VanityNameserverClient`

Provides access to Vanity Nameserver functionality for a specific domain. Created via `NameCom::vanity_ns("example.org")`.

* `pub async fn list(&self) -> Result<Vec<VanityNameserver>>`: Retrieves a list of all vanity nameservers for the domain. This method handles pagination internally.
* `pub async fn get(&self, hostname: &str) -> Result<VanityNameserver>`: Retrieves a single vanity nameserver by its hostname.
  * `hostname` - The hostname of the vanity nameserver (e.g., "ns1.example.org").
* `pub async fn create(&self, payload: VanityNsCreatePayload<'_>) -> Result<VanityNameserver>`: Creates a new vanity nameserver.
* `pub async fn update(&self, hostname: &str, payload: VanityNsUpdatePayload<'_>) -> Result<VanityNameserver>`: Updates an existing vanity nameserver.
  * `hostname` - The hostname of the vanity nameserver to update.
  * `payload` - A struct with the new IP addresses.
* `pub async fn delete(&self, hostname: &str) -> Result<()>`: Deletes a vanity nameserver by its hostname.
  * `hostname` - The hostname of the vanity nameserver to delete.

## 6. Name.com Types

### `name_com::types::Hello`

`pub struct Hello`: The response for a successful "hello" command. This confirms connectivity to the Name.com API service.

* `pub motd: String`
* `pub server_name: String`
* `pub server_time: String`
* `pub username: String`

### `name_com::types::Contact`

`pub struct Contact`: A contact of a domain or an account. When sent to the API, a contact replaces the stored one whole, so every field the TLD requires must be set.

* `pub first_name: Option<String>`
* `pub last_name: Option<String>`
* `pub company_name: Option<String>`
* `pub address1: Option<String>`
* `pub address2: Option<String>`
* `pub city: Option<String>`
* `pub state: Option<String>`
* `pub zip: Option<String>`
* `pub country: Option<String>`: The ISO 3166-1 alpha-2 code.
* `pub email: Option<String>`
* `pub phone: Option<String>`
* `pub fax: Option<String>`
* `pub is_verified: Option<bool>`: Set by the API and never sent.
* `pub verification_id: Option<i64>`: Set by the API and never sent.

### `name_com::types::Contacts`

`pub struct Contacts`: The contacts of a domain or an account by role.

* `pub registrant: Option<Contact>`
* `pub admin: Option<Contact>`
* `pub tech: Option<Contact>`
* `pub billing: Option<Contact>`

### `name_com::account::types::CreateAccountPayload`

`pub struct CreateAccountPayload<'a>`: The details of an account to create. `Debug` hides the password.

* `pub account_name: Option<&'a str>`
* `pub password: Option<&'a str>`
* `pub auto_renew: Option<bool>`
* `pub contacts: Option<&'a Contacts>`

### `name_com::account::types::CreateAccountResponse`

`pub struct CreateAccountResponse`: The new account and the API token made for it. `Debug` hides the token.

* `pub account_name: String`
* `pub api_token: String`
* `pub api_token_name: String`

### `name_com::contact_verification::types::UnverifiedContact`

`pub struct UnverifiedContact`: A contact that has not been verified yet.

* `pub verification_id: i64`
* `pub create_date: String`
* `pub verify_by: String`: The deadline, after which the contact's domains may be suspended.
* `pub email: String`
* `pub domains: Vec<String>`

### `name_com::contact_verification::types::ContactVerificationResend`

`pub struct ContactVerificationResend`: The outcome of asking for another verification email.

* `pub sent: bool`
* `pub verification_id: i64`
* `pub next_eligible_at: String`: The earliest time another email may be requested.

### `name_com::dns::types::DnsRecord`

`pub struct DnsRecord`: Represents a single DNS record as returned by the API.

* `pub id: i32`
* `pub domain_name: String`
* `pub host: Option<String>`
* `pub fqdn: String`
* `pub r#type: String`
* `pub answer: String`
* `pub ttl: i64`
* `pub priority: Option<i64>`

### `name_com::dns::types::DnsRecordPayload`

`pub struct DnsRecordPayload<'a>`: The request body used for creating or updating a DNS record.

* `pub host: Option<&'a str>`
* `pub r#type: &'a str`
* `pub answer: &'a str`
* `pub ttl: i64`
* `pub priority: Option<i64>`

### `name_com::dns::types::DnssecRecord`

`pub struct DnssecRecord`: Represents a single DNSSEC record.

* `pub domain_name: String`
* `pub digest: String`
* `pub digest_type: i32`
* `pub key_tag: i32`
* `pub algorithm: i32`

### `name_com::dns::types::DnssecCreatePayload`

`pub struct DnssecCreatePayload<'a>`: The request body used for creating a new DNSSEC record.

* `pub digest: &'a str`
* `pub digest_type: i32`
* `pub key_tag: i32`
* `pub algorithm: i32`

### `name_com::domain::types::Domain`

`pub struct Domain`: Represents a single domain in a Name.com account. This is used as a response payload from most domain endpoints.

* `pub domain_name: String`
* `pub create_date: String`
* `pub expire_date: String`
* `pub autorenew_enabled: bool`
* `pub locked: bool`
* `pub privacy_enabled: bool`
* `pub contacts: Contacts`
* `pub nameservers: Vec<String>`
* `pub renewal_price: Option<f64>`
* `pub locks: Vec<String>`: The locks in force, such as "TransferLock".
* `pub transfer_lock_expires_at: Option<String>`

### `name_com::domain::types::ListDomainsOptions`

`pub struct ListDomainsOptions<'a>`: Filters for listing domains. The default matches every domain. Dates are `YYYY-MM-DD`.

* `pub sort: Option<&'a str>`
* `pub dir: Option<&'a str>`: "asc" or "desc".
* `pub domain_name: Option<&'a str>`
* `pub tld: Option<&'a str>`
* `pub locked: Option<bool>`
* `pub create_date: Option<&'a str>`
* `pub create_date_start: Option<&'a str>`
* `pub create_date_end: Option<&'a str>`
* `pub expire_date: Option<&'a str>`
* `pub expire_date_start: Option<&'a str>`
* `pub expire_date_end: Option<&'a str>`
* `pub privacy_enabled: Option<bool>`
* `pub is_premium: Option<bool>`
* `pub autorenew_enabled: Option<bool>`
* `pub order_id: Option<i32>`
* `pub include_renewal_price: Option<bool>`

### `name_com::domain::types::DomainCreatePayload`

`pub struct DomainCreatePayload<'a>`: The domain to register.

* `pub domain_name: &'a str`
* `pub autorenew_enabled: Option<bool>`
* `pub locked: Option<bool>`
* `pub privacy_enabled: Option<bool>`
* `pub nameservers: Option<Vec<&'a str>>`
* `pub contacts: Option<Contacts>`: The account's default contacts are used when this is `None`.

### `name_com::domain::types::DomainClaimsAcceptance`

`pub struct DomainClaimsAcceptance<'a>`: A trademark claim the customer has accepted, from `DomainInfoClient::claims`.

* `pub claim_id: &'a str`
* `pub not_before: &'a str`
* `pub not_after: &'a str`

### `name_com::domain::types::CreateDomainRequest`

`pub struct CreateDomainRequest<'a>`: The request body for registering a domain.

* `pub domain: DomainCreatePayload<'a>`
* `pub purchase_price: Option<f64>`: Required for a premium domain.
* `pub purchase_type: Option<&'a str>`
* `pub tld_requirements: Option<HashMap<&'a str, &'a str>>`: The fields named by `DomainInfoClient::requirements`.
* `pub claims: Option<DomainClaimsAcceptance<'a>>`
* `pub years: Option<i32>`
* `pub promo_code: Option<&'a str>`

### `name_com::domain::types::CreateDomainResponse`

`pub struct CreateDomainResponse`: The response after successfully creating a domain.

* `pub domain: Domain`
* `pub order: i32`
* `pub total_paid: f64`

### `name_com::domain::types::UpdateDomainPayload`

`pub struct UpdateDomainPayload`: Request body for updating a domain's lock/autorenew/privacy status.

* `pub autorenew_enabled: Option<bool>`
* `pub locked: Option<bool>`
* `pub privacy_enabled: Option<bool>`

### `name_com::domain::types::GetAuthCodeResponse`

`pub struct GetAuthCodeResponse`: Response for a GetAuthCode request. `Debug` hides the code.

* `pub auth_code: String`

### `name_com::domain::types::AvailabilityResult`

`pub struct AvailabilityResult`: The result of an availability check for a single domain.

* `pub domain_name: String`
* `pub purchasable: bool`
* `pub premium: bool`
* `pub purchase_price: f64`
* `pub purchase_type: String`
* `pub renewal_price: f64`
* `pub sld: String`
* `pub tld: String`
* `pub reason: Option<String>`: Why the domain cannot be bought.

### `name_com::domain::types::CheckAvailabilityResponse`

`pub struct CheckAvailabilityResponse`: The response from a domain availability check.

* `pub results: Vec<AvailabilityResult>`

### `name_com::domain::types::SearchPayload`

`pub struct SearchPayload<'a>`: The request body for searching domain suggestions.

* `pub keyword: &'a str`
* `pub timeout: Option<i32>`: How long the search may take, in milliseconds.
* `pub tld_filter: Option<Vec<&'a str>>`
* `pub purchase_type: Option<&'a str>`

### `name_com::domain::types::ZoneCheckResult`

`pub struct ZoneCheckResult`: The result of a zone check for a single domain.

* `pub domain_name: String`
* `pub available: Option<bool>`: `None` when the zone file cannot tell.

### `name_com::domain::types::ZoneCheckResponse`

`pub struct ZoneCheckResponse`: The response from a zone check.

* `pub results: Vec<ZoneCheckResult>`
* `pub total: i32`
* `pub removed: Option<i32>`: How many invalid names were left out.

### `name_com::domain::types::DomainPricing`

`pub struct DomainPricing`: A domain's prices in US dollars.

* `pub premium: bool`
* `pub purchase_price: Option<f64>`
* `pub renewal_price: Option<f64>`
* `pub transfer_price: Option<f64>`

### `name_com::domain::types::PurchasePayload`

`pub struct PurchasePayload`: The request body for buying a renewal or WHOIS privacy.

* `pub purchase_price: Option<f64>`: Required when renewing a premium domain.
* `pub years: Option<i32>`

### `name_com::domain::types::PurchaseResponse`

`pub struct PurchaseResponse`: The response after buying a renewal or WHOIS privacy.

* `pub domain: Option<Domain>`
* `pub order: Option<i32>`
* `pub total_paid: Option<f64>`

### `name_com::domain_info::types::TldInfo`

`pub struct TldInfo`: What a TLD supports.

* `pub tld: String`
* `pub cc_tld: bool`
* `pub supports_transfer_lock: bool`
* `pub supports_dnssec: bool`
* `pub supports_premium: bool`
* `pub supports_privacy: bool`
* `pub supports_internal_transfer: bool`
* `pub requires_pre_delegation: bool`
* `pub expiration_grace_period: i32`: In days.
* `pub allowed_registration_years: Vec<i32>`
* `pub idn_languages: HashMap<String, String>`
* `pub hsts: bool`
* `pub min_domain_length: i32`
* `pub min_idn_domain_length: Option<i32>`
* `pub registry_operator: String`
* `pub claims_check_required: Vec<String>`: The purchase types that need a claims check first.
* `pub require_idn_sld: bool`

### `name_com::domain_info::types::Required`

`pub enum Required`: Whether a field is mandatory. The API sends a boolean or text.

* `Always(bool)`
* `Text(String)`

### `name_com::domain_info::types::RequirementFieldOption`

`pub struct RequirementFieldOption`: One choice of an "enum" field.

* `pub value: String`
* `pub label: Option<String>`
* `pub fields: Option<HashMap<String, RequirementField>>`: Further fields that apply when this option is chosen.

### `name_com::domain_info::types::RequirementOptions`

`pub enum RequirementOptions`: The choices of an "enum" field.

* `Detailed(Vec<RequirementFieldOption>)`
* `Values(Vec<String>)`

### `name_com::domain_info::types::RequirementField`

`pub struct RequirementField`: One field a registration must or may supply.

* `pub description: Option<String>`
* `pub r#type: String`: "string", "notice", "acknowledgement", "enum" or "boolean".
* `pub required: Required`
* `pub label: Option<String>`
* `pub validation: Option<String>`: The rule the value must meet, such as "valid_email".
* `pub options: Option<RequirementOptions>`
* `pub required_when: Option<String>`
* `pub fields: Option<HashMap<String, RequirementField>>`
* `pub value: Option<String>`: The exact value to submit for an "acknowledgement".

### `name_com::domain_info::types::RequirementGroup`

`pub struct RequirementGroup`: A named group of requirement fields.

* `pub description: Option<String>`
* `pub fields: HashMap<String, RequirementField>`

### `name_com::domain_info::types::TldRequirements`

`pub struct TldRequirements`: Everything a TLD requires to register a domain.

* `pub tld_info: TldInfo`
* `pub contacts: RequirementGroup`: Keyed by contact role, such as "registrant".
* `pub requirements: RequirementGroup`: Keyed by the names `CreateDomainRequest::tld_requirements` takes.

### `name_com::domain_info::types::TrademarkClaim`

`pub struct TrademarkClaim`: A trademark a domain may infringe on.

* `pub trademark: String`
* `pub holder: String`
* `pub jurisdiction: Option<String>`
* `pub registration_number: Option<String>`
* `pub description: Option<String>`
* `pub notice_html: Option<String>`
* `pub confidence: Option<f64>`

### `name_com::domain_info::types::DomainClaims`

`pub struct DomainClaims`: The result of a claims check.

* `pub domain: String`
* `pub claims: Vec<TrademarkClaim>`
* `pub claims_process_active: bool`
* `pub claim_id: Option<String>`
* `pub not_before: Option<String>`
* `pub not_after: Option<String>`
* `pub claims_notice: Option<String>`: The notice the customer must accept.

### `name_com::email_forwarding::types::EmailForwarding`

`pub struct EmailForwarding`: Represents a single email forwarding rule.

* `pub domain_name: String`
* `pub email_box: String`: The part before the `@`.
* `pub email_to: String`

### `name_com::notifications::types::Subscription`

`pub struct Subscription`: Represents a webhook subscription.

* `pub id: i32`
* `pub event_name: String`
* `pub url: String`
* `pub active: bool`
* `pub create_date: String`
* `pub update_date: Option<String>`

### `name_com::notifications::types::SubscriptionUpdatePayload`

`pub struct SubscriptionUpdatePayload<'a>`: The request body used for changing a subscription. At least one field must be set.

* `pub url: Option<&'a str>`
* `pub active: Option<bool>`

### `name_com::notifications::types::WebhookPayload`

`pub struct WebhookPayload`: The body name.com posts to a webhook URL. This type does not check the `X-NAMECOM-SIGNATURE` header.

* `pub event_id: String`
* `pub event: WebhookEvent`

### `name_com::notifications::types::WebhookEvent`

`pub enum WebhookEvent`: The event a webhook reports, chosen by its `eventName`.

* `AccountCreditBalanceChange { account_id: Option<i64>, balance: Option<f64> }`
* `AccountDomainRemoval { domain_name: String, reason: String, expire_date: String }`
* `DomainLockStatusChange { domain_name: String, action: String, lock_type: String, registry_statuses: Vec<String> }`
* `DomainTransferStatusChange { domain_name: String, status: String, warning: Option<String> }`
* `DomainTransferOutStatusChange { domain_name: String, status: String, registry_client_id: Option<String> }`
* `ContactVerificationStatusChange { domains: Vec<String>, verification_id: i64, verification: ContactVerificationStatus }`
* `DomainTransferInternalIn { source_account_id: i32, destination_account_id: i32, status: String, occurred_at: String, domain: Box<Domain> }`
* `DomainTransferInternalOut { transfer_id: Option<i32>, source_account_id: i32, destination_account_id: i32, status: String, occurred_at: String, domain: Box<Domain> }`
* `DomainRegistryRejection { domain_name: String, order_id: i32, order_item_id: i32, occurred_at: String, reason: Option<String> }`
* `DomainRegistryComplianceNotice(Box<RegistryComplianceNotice>)`
* `DomainExpiration { domain_name: String, expiration_date: String }`
* `Unknown`: An event this crate does not know. Its name and fields are in the body you received.

### `name_com::notifications::types::ContactVerificationStatus`

`pub struct ContactVerificationStatus`: A contact's verification state.

* `pub status: String`: "verified" or "unverified".
* `pub verify_by: Option<String>`: Set while unverified.

### `name_com::notifications::types::RegistryComplianceNotice`

`pub struct RegistryComplianceNotice`: A policy issue a registry reports for a domain.

* `pub domain_name: String`
* `pub policy: String`
* `pub policy_name: String`
* `pub policy_url: String`
* `pub registry_name: String`
* `pub registry_email: Option<String>`
* `pub original_message_id: Option<String>`
* `pub issue_description: String`
* `pub remediation_instructions: String`
* `pub agreement_reminder: String`
* `pub noncompliance_consequences: String`
* `pub contact_instructions: String`
* `pub compliance_deadline: String`
* `pub remediation_period_days: i32`

### `name_com::orders::types::ListOrdersOptions`

`pub struct ListOrdersOptions<'a>`: Filters for listing orders. The default matches every order.

* `pub dir: Option<&'a str>`: "asc" or "desc".
* `pub domain_name: Option<&'a str>`
* `pub tld: Option<&'a str>`
* `pub create_date_start: Option<&'a str>`
* `pub create_date_end: Option<&'a str>`
* `pub r#type: Option<&'a str>`
* `pub order_status: Option<&'a str>`: "success", "failed", "initialized", "review" or "started".

### `name_com::orders::types::OrderItem`

`pub struct OrderItem`: One item of an order.

* `pub id: i32`
* `pub name: Option<String>`
* `pub tld: Option<String>`
* `pub r#type: String`
* `pub status: String`
* `pub quantity: i32`
* `pub duration: i32`
* `pub interval: Option<String>`: The unit of `duration`, such as "year".
* `pub price: f64`
* `pub price_non_usd: Option<f64>`
* `pub original_price: Option<f64>`
* `pub tax_amount: Option<f64>`
* `pub is_refundable: bool`

### `name_com::orders::types::Order`

`pub struct Order`: Represents an order.

* `pub id: Option<i32>`
* `pub create_date: Option<String>`
* `pub status: Option<String>`
* `pub registrar: Option<String>`
* `pub currency: Option<String>`
* `pub currency_rate: Option<f64>`
* `pub auth_amount: Option<f64>`
* `pub final_amount: Option<f64>`
* `pub total_capture: Option<f64>`
* `pub total_refund: Option<f64>`
* `pub order_items: Vec<OrderItem>`

### `name_com::orders::types::RefundItemResult`

`pub struct RefundItemResult`: The outcome for one refunded item.

* `pub order_id: i32`
* `pub order_item_id: i32`
* `pub order_item_status: String`: "refunded", "failed", "initialized" or "canceled".
* `pub refund_amount: f64`
* `pub message: Option<String>`

### `name_com::orders::types::RefundResponse`

`pub struct RefundResponse`: The outcome of a refund request.

* `pub results: Vec<RefundItemResult>`
* `pub total_refund_amount: f64`

### `name_com::pricing::types::TldPrice`

`pub struct TldPrice`: The prices of one TLD in US dollars. A price is `None` when the TLD does not offer that order type.

* `pub tld: String`
* `pub duration: i32`: In years.
* `pub registration_price: Option<f64>`
* `pub registration_retail_price: Option<f64>`
* `pub registration_original_price: Option<f64>`
* `pub renewal_price: Option<f64>`
* `pub renewal_retail_price: Option<f64>`
* `pub renewal_original_price: Option<f64>`
* `pub domain_restoration_price: Option<f64>`
* `pub domain_restoration_retail_price: Option<f64>`
* `pub domain_restoration_original_price: Option<f64>`
* `pub transfer_in_price: Option<f64>`
* `pub transfer_in_retail_price: Option<f64>`
* `pub transfer_in_original_price: Option<f64>`

### `name_com::pricing::types::PremiumDomainsDownload`

`pub struct PremiumDomainsDownload`: A temporary link to the premium domain list. `Debug` hides the link, which grants access by itself.

* `pub download_url: String`
* `pub expire_date: String`

### `name_com::transfers::types::Transfer`

`pub struct Transfer`: Represents a transfer into the account.

* `pub domain_name: String`
* `pub status: String`: Such as "pending_transfer", "completed" or "failed".

### `name_com::transfers::types::CreateTransferPayload`

`pub struct CreateTransferPayload<'a>`: The request body used for transferring a domain from another registrar. `Debug` hides the auth code.

* `pub domain_name: &'a str`
* `pub auth_code: &'a str`
* `pub privacy_enabled: Option<bool>`
* `pub purchase_price: Option<f64>`: Required for a premium domain.
* `pub contacts: Option<&'a Contacts>`

### `name_com::transfers::types::TransferWarnings`

`pub struct TransferWarnings`: Registry statuses that may stop a transfer.

* `pub message: Option<String>`
* `pub statuses: Vec<String>`

### `name_com::transfers::types::CreateTransferResponse`

`pub struct CreateTransferResponse`: The response after starting a transfer.

* `pub order: i32`
* `pub total_paid: f64`
* `pub transfer: Transfer`
* `pub warnings: Option<TransferWarnings>`

### `name_com::transfers::types::CancelTransferOutResponse`

`pub struct CancelTransferOutResponse`: The response after cancelling a transfer to another registrar.

* `pub domain_name: String`
* `pub status: String`

### `name_com::transfers::types::InternalTransferPayload`

`pub struct InternalTransferPayload<'a>`: The request body used for moving a domain from another name.com account. `Debug` hides the auth code.

* `pub domain_name: &'a str`
* `pub auth_code: &'a str`
* `pub contacts: Option<&'a Contacts>`

### `name_com::transfers::types::TransferEligibility`

`pub struct TransferEligibility`: Whether a domain can be moved between name.com accounts.

* `pub domain_name: String`
* `pub at_name: bool`: Whether the domain is registered at name.com.
* `pub supports_internal_transfer: bool`

### `name_com::url_forwarding::types::UrlForwardingRecord`

`pub struct UrlForwardingRecord`: Represents a single URL forwarding record.

* `pub id: Option<i32>`
* `pub domain_name: String`
* `pub host: String`
* `pub forwards_to: String`
* `pub r#type: String`
* `pub title: Option<String>`
* `pub meta: Option<String>`

### `name_com::url_forwarding::types::UrlForwardingCreatePayload`

`pub struct UrlForwardingCreatePayload<'a>`: The request body used for creating a new URL forwarding record.

* `pub domain_name: &'a str`
* `pub host: &'a str`
* `pub forwards_to: &'a str`
* `pub r#type: &'a str`
* `pub title: Option<&'a str>`
* `pub meta: Option<&'a str>`

### `name_com::url_forwarding::types::UrlForwardingUpdatePayload`

`pub struct UrlForwardingUpdatePayload<'a>`: The request body used for updating an existing URL forwarding record. Note that `host` and `domainName` are not included as they are part of the URL path.

* `pub forwards_to: &'a str`
* `pub r#type: &'a str`
* `pub title: Option<&'a str>`
* `pub meta: Option<&'a str>`

### `name_com::url_forwarding::types::UrlForwardingPatchPayload`

`pub struct UrlForwardingPatchPayload<'a>`: The request body used for updating a URL forwarding record by its ID. Unset fields keep their value.

* `pub host: Option<&'a str>`
* `pub forwards_to: Option<&'a str>`
* `pub r#type: Option<&'a str>`
* `pub title: Option<&'a str>`
* `pub meta: Option<&'a str>`

### `name_com::vanity_ns::types::VanityNameserver`

`pub struct VanityNameserver`: Represents a single vanity nameserver.

* `pub domain_name: String`
* `pub hostname: String`
* `pub ips: Vec<String>`

### `name_com::vanity_ns::types::VanityNsCreatePayload`

`pub struct VanityNsCreatePayload<'a>`: The request body used for creating a new vanity nameserver.

* `pub hostname: &'a str`
* `pub ips: Vec<&'a str>`

### `name_com::vanity_ns::types::VanityNsUpdatePayload`

`pub struct VanityNsUpdatePayload<'a>`: The request body used for updating an existing vanity nameserver.

* `pub ips: Vec<&'a str>`

## 7. Error Handling

### `registrar::Result`

`pub type Result<T> = std::result::Result<T, Error>`: The return type of every fallible call.

### `registrar::Error`

`pub enum Error`: The error of both clients.

* `Http(fibre_http::Error)`: The request failed or timed out. Porkbun answers with a failing status and no message also give this.
* `Json(serde_json::Error)`: A request could not be written as JSON or a response could not be read.
* `Api(ApiError)`: The provider answered with an error.
* `NoDryRun(String)`: A call inside `porkbun::Porkbun::dry_run` has no dry run and was not sent. Holds its path. Requires the `porkbun` feature.

### `registrar::ApiError`

`pub struct ApiError`: An error a provider answered with. `Display` shows the message.

* `pub status: u16`: The HTTP status. Porkbun can report an error with status 200.
* `pub code: Option<String>`: Porkbun's name for the error, such as "INVALID_DOMAIN". Name.com sends none.
* `pub message: String`: The message as the provider sent it.
* `pub retry_after: Option<Duration>`: How long to wait before trying again, when the provider says so.
