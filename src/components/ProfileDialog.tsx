import { ImagePlus, Trash2 } from "lucide-react";
import { useRef, useState, type FormEvent } from "react";
import { errorText } from "../state/notifications";
import { useSettings, useText } from "../state/settings";
import { Avatar } from "./Avatar";
import { AvatarEditor } from "./AvatarEditor";
import { EpicAccount } from "./EpicAccount";
import { Modal } from "./Modal";
import { typeLatin } from "./latinKeys";
import { Button, Switch } from "./ui";

export function ProfileDialog({ onClose }: { onClose(): void }) {
  const { profile, saveProfile } = useSettings();
  const t = useText();
  const [name, setName] = useState(profile.name);
  const [latin, setLatin] = useState(false);
  const [avatar, setAvatar] = useState(profile.avatar);
  const [image, setImage] = useState<ImageBitmap | null>(null);
  const [error, setError] = useState<string | null>(null);
  const fileInput = useRef<HTMLInputElement>(null);

  const openImage = async (file: File | undefined) => {
    if (!file) return;
    try {
      setImage(await createImageBitmap(file));
      setError(null);
    } catch {
      setError(t.badImage);
    }
  };

  const save = async (event: FormEvent) => {
    event.preventDefault();
    try {
      await saveProfile({ name: name.trim(), avatar });
      onClose();
    } catch (reason) {
      setError(errorText(reason));
    }
  };

  return (
    <Modal labelledBy="profile-title" className="ec-profile-dialog" onClose={onClose}>
      <div className="flex flex-col gap-6 p-6">
        <h2 id="profile-title" className="text-xl font-bold">
          {image ? t.avatar : t.profile}
        </h2>
        {image ? (
          <AvatarEditor
            image={image}
            onCancel={() => setImage(null)}
            onDone={(dataUrl) => {
              setAvatar(dataUrl);
              setImage(null);
            }}
          />
        ) : (
          <form onSubmit={save} className="flex flex-col gap-5">
            <div className="flex items-center gap-5">
              <Avatar profile={{ name, avatar }} className="size-24 text-4xl" />
              <div className="flex flex-col items-start gap-2">
                <Button onClick={() => fileInput.current?.click()}>
                  <ImagePlus size={16} aria-hidden />
                  {avatar ? t.replaceImage : t.chooseImage}
                </Button>
                {avatar && (
                  <Button onClick={() => setAvatar(null)}>
                    <Trash2 size={16} aria-hidden />
                    {t.clear}
                  </Button>
                )}
              </div>
              <input
                ref={fileInput}
                type="file"
                accept="image/png,image/jpeg,image/webp,image/gif"
                hidden
                onChange={(event) => {
                  void openImage(event.target.files?.[0]);
                  // Lets the same file be chosen again.
                  event.target.value = "";
                }}
              />
            </div>
            <label className="text-sm">
              {t.name}
              <input
                type="text"
                value={name}
                maxLength={32}
                required
                onKeyDown={latin ? typeLatin : undefined}
                onChange={(event) => setName(event.target.value)}
                className="field mt-1.5 block w-full px-4 py-2.5"
              />
            </label>
            <Switch label={t.latinKeys} checked={latin} onChange={setLatin} />
            <p className="text-sm text-muted">{t.profileIsLocal}</p>
            <Button type="submit" variant="primary" disabled={!name.trim()}>
              {t.save}
            </Button>
          </form>
        )}
        {!image && <EpicAccount />}
        {error && (
          <p role="alert" className="text-sm">
            {error}
          </p>
        )}
      </div>
    </Modal>
  );
}
