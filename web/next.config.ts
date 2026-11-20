import type { NextConfig } from "next";

const config: NextConfig = {
  poweredByHeader: false,
  skipTrailingSlashRedirect: true,
  async redirects() {
    return [
      { source: "/account", destination: "/platform/account/", permanent: false },
      { source: "/checkout", destination: "/platform/checkout/", permanent: false },
      { source: "/auth/sign-in", destination: "/platform/sign-in/", permanent: false },
    ];
  },
};

export default config;
