import type { Config } from "tailwindcss";

const config: Config = {
  content: ["./src/{app,components,features,contexts,styles}/**/**.{js,ts,jsx,tsx,css,scss}"],
  theme: {
    extend: {},
  },
  plugins: [],
};
export default config;
