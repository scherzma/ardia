#ifndef ARDIA_DESKTOP_AC_DESKTOP_LINK_PRELOAD_POLICY_H_
#define ARDIA_DESKTOP_AC_DESKTOP_LINK_PRELOAD_POLICY_H_

#include <string>
#include <string_view>

namespace ardia::desktop_link_preload {

inline constexpr std::string_view kActingWords[] = {
    "logout",   "log-out", "log_out",  "logoff", "signout", "sign-out",
    "sign_out", "signoff", "login",    "signin", "sign-in", "auth",
    "token",    "nonce",   "csrf",     "delete", "remove",  "cancel",
    "confirm",  "approve", "accept",   "reject", "revoke",  "subscribe",
    "vote",     "cart",    "checkout", "order",  "buy",     "pay",
    "download", "export",  "action=",  "mode=",  "cmd=",    "do=",
};
inline constexpr std::string_view kActingLinks =
    "[download],[onclick],[rel~='nofollow'i],[role='button'i],[ping],"
    "[data-method],[data-turbo-method],[data-remote],[data-confirm]";

inline std::string Rule(std::string_view eagerness) {
  std::string rule = R"([{"source":"document","where":{"and":[)"
                     R"({"href_matches":"/*"},{"not":{"selector_matches":")";
  for (std::string_view word : kActingWords) {
    rule.append("[href*='").append(word).append("'i],");
  }
  rule.append(kActingLinks);
  rule.append(R"("}}]},"eagerness":")").append(eagerness).append(R"("}])");
  return rule;
}

inline std::string QuotedAgain(std::string_view json) {
  std::string quoted;
  for (char ch : json) {
    if (ch == '"') {
      quoted.push_back('\\');
    }
    quoted.push_back(ch);
  }
  return quoted;
}

inline std::string FeatureValue(std::string_view json) {
  constexpr std::string_view kHex = "0123456789ABCDEF";
  constexpr std::string_view kEscaped = "%,:/<\"\\{}";
  std::string value;
  for (char ch : json) {
    if (kEscaped.find(ch) == std::string_view::npos) {
      value.push_back(ch);
      continue;
    }
    const auto byte = static_cast<unsigned char>(ch);
    value.push_back('%');
    value.push_back(kHex[byte >> 4]);
    value.push_back(kHex[byte & 15]);
  }
  return value;
}

inline std::string Feature() {
  const std::string rules = R"({"prefetch":)" + Rule("eager") +
                            R"(,"prerender":)" + Rule("moderate") + "}";
  return "AutoSpeculationRules:config/" +
         FeatureValue(R"({"url_match_pattern_to_speculation_rules":{"*":")" +
                      QuotedAgain(rules) + R"("}})");
}

}

#endif
