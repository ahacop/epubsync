-- Migration 8: the collections sync made on each device.
--
-- Sync makes one Kobo collection per tag. A row here says the app wrote
-- to the collection of that name on that device. When no book carries
-- the tag any more, sync takes the app's books off that collection and
-- deletes it when it is empty. A collection with no row here is one the
-- reader made on the device, and sync leaves it alone.

CREATE TABLE device_collections (
    device_serial TEXT NOT NULL REFERENCES devices(serial),
    name TEXT NOT NULL,
    PRIMARY KEY (device_serial, name)
);
