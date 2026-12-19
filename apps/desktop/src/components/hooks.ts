import { useCallback, useEffect, useState } from "react";
import { api, RoomInfo, Supplier } from "../api";

/** The supplier list (B&Q, Howdens, IKEA, Wickes and any the owner added). */
export function useSuppliers() {
  const [suppliers, setSuppliers] = useState<Supplier[]>([]);
  const reload = useCallback(() => { api.listRetailers().then(setSuppliers).catch(() => undefined); }, []);
  useEffect(() => { reload(); }, [reload]);
  return { suppliers, reload };
}

/** The rooms and the categories suggested under each. */
export function useTaxonomy() {
  const [rooms, setRooms] = useState<RoomInfo[]>([]);
  useEffect(() => { api.taxonomy().then(setRooms).catch(() => undefined); }, []);
  return rooms;
}

export function roomName(rooms: RoomInfo[], id: string): string {
  return rooms.find((r) => r.id === id)?.label ?? id;
}
