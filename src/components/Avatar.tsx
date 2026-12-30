import type { Profile } from "../types";

/** Shows the first letter of the name until a picture is chosen. */
export function Avatar({ profile, className }: { profile: Profile; className: string }) {
  return profile.avatar ? (
    <img
      src={profile.avatar}
      alt=""
      className={`shrink-0 rounded-full object-cover ${className}`}
    />
  ) : (
    <span
      aria-hidden
      className={`grid shrink-0 place-items-center rounded-full bg-accent font-semibold text-on-accent ${className}`}
    >
      {[...profile.name.trim()][0]?.toUpperCase()}
    </span>
  );
}
