use bytes::{Buf, BufMut, BytesMut};
use enum_ordinalize::Ordinalize;
use std::collections::{HashMap, HashSet};
use std::hash::Hash;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use uuid::Uuid;

pub type Deserializer<T> = fn(&mut BytesMut) -> T;
pub type Serializer<T> = fn(&mut BytesMut, &T);

pub trait PacketBuf {
    fn get_bool(&mut self) -> bool;
    fn get_byte_array(&mut self) -> Vec<u8>;
    fn get_hash_map<K: Eq + Hash, V>(
        &mut self,
        des_k: Deserializer<K>,
        des_v: Deserializer<V>,
    ) -> HashMap<K, V>;
    fn get_hash_set<T: Eq + Hash>(&mut self, des_t: Deserializer<T>) -> HashSet<T>;
    fn get_java_date(&mut self) -> SystemTime;
    fn get_option<T>(&mut self, des_t: Deserializer<T>) -> Option<T>;
    fn get_ordinal<T: Ordinalize<VariantType = u8>>(&mut self) -> T;
    fn get_string(&mut self) -> String;
    fn get_uuid(&mut self) -> Uuid;
    fn get_vec<T>(&mut self, des_t: Deserializer<T>) -> Vec<T>;
}

pub trait PacketBufMut {
    fn put_bool(&mut self, b: &bool);
    fn put_byte_array(&mut self, v: &Vec<u8>);
    fn put_hash_map<K, V>(&mut self, m: &HashMap<K, V>, ser_k: Serializer<K>, ser_v: Serializer<V>);
    fn put_hash_set<T>(&mut self, s: &HashSet<T>, ser_t: Serializer<T>);
    fn put_java_date(&mut self, t: SystemTime);
    fn put_option<T>(&mut self, t: &Option<T>, ser_t: Serializer<T>);
    fn put_ordinal<T: Ordinalize<VariantType = u8>>(&mut self, t: &T);
    fn put_string(&mut self, s: &String);
    fn put_uuid(&mut self, u: &Uuid);
    fn put_vec<T>(&mut self, v: &Vec<T>, ser_t: Serializer<T>);
}

impl PacketBuf for BytesMut {
    fn get_bool(&mut self) -> bool {
        match self.get_u8() {
            0 => false,
            1 => true,
            _ => panic!("invalid bool value"),
        }
    }

    fn get_byte_array(&mut self) -> Vec<u8> {
        let length = self.get_i32();
        let mut data = vec![0u8; length as usize];
        self.try_copy_to_slice(&mut data)
            .expect("Not enough bytes in src to fill result");
        data
    }

    fn get_hash_map<K: Eq + Hash, V>(
        &mut self,
        des_k: Deserializer<K>,
        des_v: Deserializer<V>,
    ) -> HashMap<K, V> {
        let length = self.get_i32();
        let mut m = HashMap::with_capacity(length as usize);
        for _ in 0..length {
            m.insert(des_k(self), des_v(self));
        }
        m
    }

    fn get_hash_set<T: Eq + Hash>(&mut self, des_t: Deserializer<T>) -> HashSet<T> {
        let length = self.get_i32();
        let mut s = HashSet::with_capacity(length as usize);
        for _ in 0..length {
            s.insert(des_t(self));
        }
        s
    }

    fn get_java_date(&mut self) -> SystemTime {
        let offset = self.get_i64();
        if offset >= 0 {
            UNIX_EPOCH + Duration::from_millis(offset as u64)
        } else {
            UNIX_EPOCH - Duration::from_millis((-offset) as u64)
        }
    }

    fn get_option<T>(&mut self, des_t: Deserializer<T>) -> Option<T> {
        if self.get_bool() {
            Some(des_t(self))
        } else {
            None
        }
    }

    fn get_ordinal<T: Ordinalize<VariantType = u8>>(&mut self) -> T {
        T::from_ordinal(self.get_u8()).unwrap()
    }

    fn get_string(&mut self) -> String {
        String::try_from(self.get_byte_array()).unwrap()
    }

    fn get_uuid(&mut self) -> Uuid {
        let mut uuid_bytes = [0u8; 16];
        self.copy_to_slice(&mut uuid_bytes);
        Uuid::from_bytes(uuid_bytes)
    }

    fn get_vec<T>(&mut self, des_t: Deserializer<T>) -> Vec<T> {
        let length = self.get_i32();
        let mut v = Vec::with_capacity(length as usize);
        for _ in 0..length {
            v.push(des_t(self));
        }
        v
    }
}

impl PacketBufMut for BytesMut {
    fn put_bool(&mut self, b: &bool) {
        self.put_u8(if *b { 1 } else { 0 });
    }

    fn put_byte_array(&mut self, v: &Vec<u8>) {
        self.put_i32(v.len() as i32);
        self.put_slice(v);
    }

    fn put_hash_map<K, V>(
        &mut self,
        m: &HashMap<K, V>,
        ser_k: Serializer<K>,
        ser_v: Serializer<V>,
    ) {
        self.put_i32(m.len() as i32);
        for e in m {
            ser_k(self, e.0);
            ser_v(self, e.1);
        }
    }

    fn put_hash_set<T>(&mut self, s: &HashSet<T>, ser_t: Serializer<T>) {
        self.put_i32(s.len() as i32);
        for t in s {
            ser_t(self, t);
        }
    }

    fn put_java_date(&mut self, t: SystemTime) {
        self.put_i64(t.duration_since(UNIX_EPOCH).unwrap().as_millis() as i64);
    }

    fn put_option<T>(&mut self, t: &Option<T>, ser_t: Serializer<T>) {
        match t {
            Some(value) => {
                self.put_bool(&true);
                ser_t(self, value)
            }
            None => {
                self.put_bool(&false);
            }
        }
    }

    fn put_ordinal<T: Ordinalize<VariantType = u8>>(&mut self, t: &T) {
        self.put_u8(t.ordinal());
    }

    fn put_string(&mut self, s: &String) {
        self.put_i32(s.len() as i32);
        self.put_slice(s.as_bytes());
    }

    fn put_uuid(&mut self, u: &Uuid) {
        self.put_slice(u.as_bytes());
    }

    fn put_vec<T>(&mut self, v: &Vec<T>, ser_t: Serializer<T>) {
        self.put_i32(v.len() as i32);
        for t in v {
            ser_t(self, t);
        }
    }
}
