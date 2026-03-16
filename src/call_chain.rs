use crate::types::{BossGt3CallChainReport, BossGt3CallChainStep};

pub fn boss_apk_gt3_call_chain() -> BossGt3CallChainReport {
    BossGt3CallChainReport {
        provider: "geetest-gt3",
        sdk_version: "4.4.2.1",
        signer_boundary: "libyzwg.so only signs and encodes requests; GT3 challenge handling lives in the APK SDK path",
        steps: vec![
            BossGt3CallChainStep {
                stage: "entrypoint",
                java_entry: "MachineVerifyActivity.onCreate",
                dex_evidence: "new c4(ir.a.f120141v3).h(...).g(...).f(this)",
                endpoint: None,
                input: "business page enters machine verify",
                output: "captcha facade initialized",
                note: "Boss starts from a unified captcha facade instead of directly calling GT3 SDK methods.",
            },
            BossGt3CallChainStep {
                stage: "provider_discovery",
                java_entry: "c4.f",
                dex_evidence: "SimpleApiRequest.GET(ir.a.f120141v3)",
                endpoint: Some("/zpsecureflow/captcha/gettype"),
                input: "standard signed request via base request stack",
                output: "GetCaptchaTypeResponse",
                note: "Service decides which provider to use. GT3 is only one branch.",
            },
            BossGt3CallChainStep {
                stage: "provider_selection",
                java_entry: "c4.e -> p50.b.a(captchaType)",
                dex_evidence: "1 -> new d(); 4 -> new h()",
                endpoint: None,
                input: "captchaType/startCaptcha/wyCaptchaId/wyCaptchaType",
                output: "GT3 provider p50.d or Netease provider p50.h",
                note: "captchaType=1 selects GT3, captchaType=4 selects Netease.",
            },
            BossGt3CallChainStep {
                stage: "sdk_bootstrap",
                java_entry: "p50.d.show",
                dex_evidence: "GT3ConfigBean + GT3GeetestUtils.init/startCustomFlow",
                endpoint: None,
                input: "GT3ConfigBean pattern/service node/listener",
                output: "GT3 SDK UI flow",
                note: "The business layer hands control to the SDK here.",
            },
            BossGt3CallChainStep {
                stage: "start_captcha_injection",
                java_entry: "p50.d$a.onButtonClick",
                dex_evidence: "setApi1Json(new JSONObject(startCaptcha)); getGeetest()",
                endpoint: None,
                input: "startCaptcha returned by /captcha/gettype",
                output: "SDK-owned challenge flow",
                note: "Boss does not locally assemble the Web demo's w payload here.",
            },
            BossGt3CallChainStep {
                stage: "sdk_result_callback",
                java_entry: "p50.d$a.onDialogResult",
                dex_evidence: "optString(geetest_challenge / geetest_validate / geetest_seccode)",
                endpoint: None,
                input: "SDK dialog result JSON",
                output: "captcha_info {type, challenge, validate, secCode}",
                note: "This is the first place where the app regains ownership of the GT3 result.",
            },
            BossGt3CallChainStep {
                stage: "server_confirmation",
                java_entry: "MachineVerifyActivity.Re",
                dex_evidence: "MachineVerifyConfirmRequest.captcha_info = str; execute()",
                endpoint: Some("/zpsecureflow/captcha/validate"),
                input: "captcha_info JSON string",
                output: "provider verification response",
                note: "The final business confirmation is still done server-side.",
            },
        ],
    }
}

pub fn boss_apk_gt3_call_chain_markdown() -> String {
    let report = boss_apk_gt3_call_chain();
    let mut out = String::new();
    out.push_str("# Boss APK GT3 Call Chain\n\n");
    out.push_str(&format!(
        "- provider: `{}`\n- sdk_version: `{}`\n- signer_boundary: {}\n\n",
        report.provider, report.sdk_version, report.signer_boundary
    ));
    out.push_str("| Stage | Java Entry | Endpoint | Input | Output | Note |\n");
    out.push_str("| --- | --- | --- | --- | --- | --- |\n");
    for step in &report.steps {
        out.push_str(&format!(
            "| {} | `{}` | {} | {} | {} | {} |\n",
            step.stage,
            step.java_entry,
            step.endpoint.unwrap_or("-"),
            step.input,
            step.output,
            step.note
        ));
    }
    out
}
