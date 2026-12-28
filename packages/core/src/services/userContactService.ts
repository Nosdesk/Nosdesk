import apiClient from '../apiClient';
import { logger } from '../utils/logger';

// ---- Types -----------------------------------------------------------------

/** The workspace's user custom-field schema (JSON-Schema subset object). */
export type UserFieldSchema = Record<string, unknown>;

export interface UserProfileFields {
  user_uuid: string;
  job_title: string | null;
  organization: string | null;
  department: string | null;
  custom_fields: Record<string, unknown>;
  /** True when the standard cols came from the directory sync (read-only). */
  directory_synced: boolean;
  /** The person's own name in this workspace; null shows their account name. */
  display_name?: string | null;
  /** Their manager here (approves requests that ask for the manager). */
  manager?: UserManagerRef | null;
}

export interface UserManagerRef {
  uuid: string;
  /** Empty for an erased person; `personName` says what to show. */
  name: string;
  erased_at: string | null;
}

export interface UserPhone {
  id: number;
  user_uuid: string;
  phone: string;
  phone_type: 'work' | 'mobile' | 'other';
  is_primary: boolean;
  /** 'microsoft' = synced/read-only; null = manual. */
  source: string | null;
  label: string | null;
}

export interface UserPhoneInput {
  phone: string;
  phone_type: string;
  is_primary?: boolean;
  label?: string | null;
}

export interface UserAddress {
  id: number;
  user_uuid: string;
  address_type: 'work' | 'home' | 'other';
  is_primary: boolean;
  street: string | null;
  city: string | null;
  region: string | null;
  postal_code: string | null;
  country: string | null;
  source: string | null;
  label: string | null;
  /** Where the address is on the map, while the workspace's map is on.
   *  Personal location: it comes over REST and nowhere else. */
  pin?: UserAddressPin | null;
}

/** An address's pin: `placed` with coordinates, or why it has none yet. */
export interface UserAddressPin {
  /** `placed`; `waiting` for the geocoder; `not_found` when it can't be
   *  placed from its text; `none` with no address to place. */
  status: 'placed' | 'waiting' | 'not_found' | 'none';
  latitude?: number;
  longitude?: number;
  /** `house`, `street`, `locality`, or `manual` for one set by hand. */
  precision?: 'house' | 'street' | 'locality' | 'manual';
  place_confirmed?: boolean;
  approximate?: boolean;
  settled_at?: string;
}

export interface UserAddressInput {
  address_type: string;
  is_primary?: boolean;
  street?: string | null;
  city?: string | null;
  region?: string | null;
  postal_code?: string | null;
  country?: string | null;
  label?: string | null;
}

// ---- Workspace user-field schema (admin) -----------------------------------

export const USER_FIELD_SCHEMA_QUERY_KEY = ['user-field-schema'] as const;

function propertiesOf(schema: UserFieldSchema): Record<string, unknown> {
  const props = schema.properties;
  return props && typeof props === 'object' && !Array.isArray(props)
    ? (props as Record<string, unknown>)
    : {};
}

/**
 * The schema as the server sends it, its `properties` laid out in the root
 * `field_order` (jsonb keeps no key order) and that key dropped, so callers
 * read the display order from key insertion. Keys the order leaves out (all
 * of them from a 1.1 server) keep their place after the ordered ones.
 */
export function orderedUserFieldSchema(raw: unknown): UserFieldSchema {
  if (!raw || typeof raw !== 'object' || Array.isArray(raw)) {
    return { type: 'object', properties: {} };
  }
  const { field_order: order, ...schema } = raw as UserFieldSchema;
  const props = propertiesOf(schema);
  const ordered: Record<string, unknown> = {};
  if (Array.isArray(order)) {
    for (const key of order) {
      if (typeof key === 'string' && key in props) ordered[key] = props[key];
    }
  }
  for (const [key, value] of Object.entries(props)) {
    if (!(key in ordered)) ordered[key] = value;
  }
  return { ...schema, properties: ordered };
}

export const getUserFieldSchema = async (): Promise<UserFieldSchema> => {
  const response = await apiClient.get('/admin/user-fields');
  return orderedUserFieldSchema(response.data);
};

/** Saves the schema with its property order as `field_order`. */
export const setUserFieldSchema = async (
  schema: UserFieldSchema,
  force = false,
): Promise<UserFieldSchema> => {
  const body = { ...schema, field_order: Object.keys(propertiesOf(schema)) };
  const response = await apiClient.put('/admin/user-fields', body, {
    params: force ? { force: 'true' } : undefined,
  });
  return orderedUserFieldSchema(response.data);
};

// ---- Per-user profile fields ------------------------------------------------

export const getUserProfileFields = async (uuid: string): Promise<UserProfileFields> => {
  const response = await apiClient.get(`/users/${uuid}/profile-fields`);
  return response.data as UserProfileFields;
};

export const setUserProfileFields = async (
  uuid: string,
  body: {
    job_title?: string | null;
    organization?: string | null;
    department?: string | null;
    custom_fields?: Record<string, unknown>;
    /** Only the person may set it; omit to keep it. */
    display_name?: string | null;
  },
): Promise<UserProfileFields> => {
  try {
    const response = await apiClient.put(`/users/${uuid}/profile-fields`, body);
    return response.data as UserProfileFields;
  } catch (error) {
    logger.error('Failed to save profile fields', { error, uuid });
    throw error;
  }
};

// ---- Phones -----------------------------------------------------------------

export const listUserPhones = async (uuid: string): Promise<UserPhone[]> => {
  const response = await apiClient.get(`/users/${uuid}/phones`);
  return response.data as UserPhone[];
};

export const addUserPhone = async (uuid: string, body: UserPhoneInput): Promise<UserPhone> => {
  const response = await apiClient.post(`/users/${uuid}/phones`, body);
  return response.data as UserPhone;
};

export const updateUserPhone = async (
  uuid: string,
  id: number,
  body: UserPhoneInput,
): Promise<UserPhone> => {
  const response = await apiClient.put(`/users/${uuid}/phones/${id}`, body);
  return response.data as UserPhone;
};

export const deleteUserPhone = async (uuid: string, id: number): Promise<void> => {
  await apiClient.delete(`/users/${uuid}/phones/${id}`);
};

// ---- Addresses --------------------------------------------------------------

export const listUserAddresses = async (uuid: string): Promise<UserAddress[]> => {
  const response = await apiClient.get(`/users/${uuid}/addresses`);
  return response.data as UserAddress[];
};

export const addUserAddress = async (uuid: string, body: UserAddressInput): Promise<UserAddress> => {
  const response = await apiClient.post(`/users/${uuid}/addresses`, body);
  return response.data as UserAddress;
};

export const updateUserAddress = async (
  uuid: string,
  id: number,
  body: UserAddressInput,
): Promise<UserAddress> => {
  const response = await apiClient.put(`/users/${uuid}/addresses/${id}`, body);
  return response.data as UserAddress;
};

export const deleteUserAddress = async (uuid: string, id: number): Promise<void> => {
  await apiClient.delete(`/users/${uuid}/addresses/${id}`);
};

/** Set or move an address's pin by hand (staff, while the workspace's map
 *  is on). It is exact from then on, and lasts until the address's text
 *  changes; a directory-synced address takes one too. */
export const setUserAddressPin = async (
  uuid: string,
  id: number,
  latitude: number,
  longitude: number,
): Promise<UserAddress> => {
  const response = await apiClient.put(`/users/${uuid}/addresses/${id}/pin`, { latitude, longitude });
  return response.data as UserAddress;
};

/** Drop a pin set by hand: the address is placed from its text again. */
export const clearUserAddressPin = async (uuid: string, id: number): Promise<UserAddress> => {
  const response = await apiClient.delete(`/users/${uuid}/addresses/${id}/pin`);
  return response.data as UserAddress;
};

/** Set or clear someone's manager (admins only). */
export async function setUserManager(
  uuid: string,
  managerUuid: string | null,
): Promise<UserManagerRef | null> {
  const { data } = await apiClient.put<{ manager: UserManagerRef | null }>(
    `/users/${uuid}/manager`,
    { manager_uuid: managerUuid },
  );
  return data.manager;
}
