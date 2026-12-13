import { NativeAvatar } from 'etavatar-native';
import type { FaceName, GestureName } from '../avatar-core/index.js';
import {
  DEFAULT_COLOR,
  DEFAULT_PRESET,
  type ColorId,
  type PresetId,
} from '../avatar/presets.js';
import type { LifecycleStateId } from '../avatar/states.js';

export interface AvatarLiveStatus {
  state: string;
  clip: string;
  face: string;
  morph: string | null;
  dragging: boolean;
}

export interface EtavatarProps {
  preset: () => PresetId;
  color: () => ColorId;
  state?: () => LifecycleStateId;
  stateSeq?: () => number;
  face?: () => FaceName | null;
  gesture?: () => { id: GestureName; seq: number } | null;
  size: () => number;
  frozen?: boolean;
  compact?: boolean;
  draggable?: boolean;
  followPointer?: boolean;
  handover?: boolean;
  onStatusChange?: (status: AvatarLiveStatus) => void;
}

export function Etavatar(props: EtavatarProps) {
  const handleStatus = props.onStatusChange
    ? (event: { value: string }) => {
        const [state = 'idle', clip = '', face = 'neutral', morph = '', dragging = '0'] =
          event.value.split('|');
        props.onStatusChange!({
          state,
          clip,
          face,
          morph: morph || null,
          dragging: dragging === '1',
        });
      }
    : undefined;

  return (
    <NativeAvatar
      preset={props.preset() ?? DEFAULT_PRESET}
      color={props.color() ?? DEFAULT_COLOR}
      state={props.state?.() ?? 'idle'}
      stateSeq={props.stateSeq?.() ?? 0}
      face={props.face?.() ?? ''}
      gesture={props.gesture?.()?.id ?? ''}
      gestureSeq={props.gesture?.()?.seq ?? 0}
      size={props.size()}
      frozen={props.frozen ?? false}
      compact={props.compact ?? false}
      draggable={props.draggable ?? false}
      followPointer={props.followPointer ?? false}
      handover={props.handover ?? true}
      onStatusChange={handleStatus}
    />
  );
}
