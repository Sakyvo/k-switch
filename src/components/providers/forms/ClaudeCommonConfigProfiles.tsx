import { CommonConfigProfiles } from "./CommonConfigProfiles";

interface ClaudeCommonConfigProfilesProps {
  profileId: string | null;
  onProfileIdChange: (profileId: string | null) => void;
  settingsConfig: string;
}

export function ClaudeCommonConfigProfiles(
  props: ClaudeCommonConfigProfilesProps,
) {
  return <CommonConfigProfiles appId="claude" {...props} />;
}
