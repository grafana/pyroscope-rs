// Copyright 2019 TiKV Project Authors. Licensed under Apache-2.0.

use std::collections::hash_map::DefaultHasher;
use std::convert::TryInto;
use std::fmt::Debug;
use std::hash::{Hash, Hasher};
use std::io::{self, BufReader, Read, Seek, SeekFrom, Write};
use std::marker::PhantomData;

use tempfile::NamedTempFile;

pub const BUCKETS: usize = 1 << 12;
pub const BUCKETS_ASSOCIATIVITY: usize = 4;
pub const BUFFER_SIZE: usize = 1 << 18;

/// A value that can be spilled to the overflow file and read back.
///
/// `encode` runs in the signal handler, so it must be async-signal-safe.
pub trait Spill: Sized {
    /// Upper bound on the number of bytes `encode` writes. Exceeding it makes
    /// the spill buffer reallocate, which is not async-signal-safe.
    const MAX_ENCODED_LEN: usize;

    fn encode(&self, out: &mut impl Write) -> io::Result<()>;
    fn decode(input: &mut impl Read) -> io::Result<Self>;
}

pub fn read_array<const N: usize>(input: &mut impl Read) -> io::Result<[u8; N]> {
    let mut bytes = [0; N];
    input.read_exact(&mut bytes)?;
    Ok(bytes)
}

#[derive(Debug)]
pub struct Entry<T> {
    pub item: T,
    pub count: isize,
}

impl<T: Default> Default for Entry<T> {
    fn default() -> Self {
        Entry {
            item: Default::default(),
            count: 0,
        }
    }
}

impl<T: Spill> Spill for Entry<T> {
    const MAX_ENCODED_LEN: usize = T::MAX_ENCODED_LEN + std::mem::size_of::<isize>();

    fn encode(&self, out: &mut impl Write) -> io::Result<()> {
        self.item.encode(out)?;
        out.write_all(&self.count.to_ne_bytes())
    }

    fn decode(input: &mut impl Read) -> io::Result<Self> {
        Ok(Entry {
            item: T::decode(input)?,
            count: isize::from_ne_bytes(read_array(input)?),
        })
    }
}

#[derive(Debug)]
pub struct Bucket<T: 'static> {
    pub length: usize,
    entries: Box<[Entry<T>; BUCKETS_ASSOCIATIVITY]>,
}

impl<T: Eq + Default> Default for Bucket<T> {
    fn default() -> Bucket<T> {
        let entries = Box::default();

        Self { length: 0, entries }
    }
}

impl<T: Eq> Bucket<T> {
    pub fn clear(&mut self) {
        self.length = 0;
    }

    pub fn add(&mut self, key: T, count: isize) -> Option<Entry<T>> {
        let mut done = false;
        self.entries[0..self.length].iter_mut().for_each(|ele| {
            if ele.item == key {
                ele.count += count;
                done = true;
            }
        });

        if done {
            None
        } else if self.length < BUCKETS_ASSOCIATIVITY {
            let ele = &mut self.entries[self.length];
            ele.item = key;
            ele.count = count;

            self.length += 1;
            None
        } else {
            let mut min_index = 0;
            let mut min_count = self.entries[0].count;
            for index in 0..self.length {
                let count = self.entries[index].count;
                if count < min_count {
                    min_index = index;
                    min_count = count;
                }
            }

            let mut new_entry = Entry { item: key, count };
            std::mem::swap(&mut self.entries[min_index], &mut new_entry);
            Some(new_entry)
        }
    }

    pub fn iter(&self) -> BucketIterator<'_, T> {
        BucketIterator::<T> {
            related_bucket: self,
            index: 0,
        }
    }
}

pub struct BucketIterator<'a, T: 'static> {
    related_bucket: &'a Bucket<T>,
    index: usize,
}

impl<'a, T> Iterator for BucketIterator<'a, T> {
    type Item = &'a Entry<T>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.index < self.related_bucket.length {
            self.index += 1;
            Some(&self.related_bucket.entries[self.index - 1])
        } else {
            None
        }
    }
}

pub struct HashCounter<T: Hash + Eq + 'static> {
    buckets: Box<[Bucket<T>; BUCKETS]>,
}

impl<T: Hash + Eq + Default + Debug> Default for HashCounter<T> {
    fn default() -> Self {
        let mut v: Vec<Bucket<T>> = Vec::with_capacity(BUCKETS);
        v.resize_with(BUCKETS, Default::default);
        let buckets = v.into_boxed_slice().try_into().unwrap();

        Self { buckets }
    }
}

impl<T: Hash + Eq> HashCounter<T> {
    pub fn clear(&mut self) {
        for bucket in self.buckets.iter_mut() {
            bucket.clear();
        }
    }

    fn hash(key: &T) -> u64 {
        let mut s = DefaultHasher::new();
        key.hash(&mut s);
        s.finish()
    }

    pub fn add(&mut self, key: T, count: isize) -> Option<Entry<T>> {
        let hash_value = Self::hash(&key);
        let bucket = &mut self.buckets[(hash_value % BUCKETS as u64) as usize];

        bucket.add(key, count)
    }

    pub fn iter(&self) -> impl Iterator<Item = &Entry<T>> {
        self.buckets.iter().flat_map(|bucket| bucket.iter())
    }
}

pub struct TempFdArray<T> {
    file: NamedTempFile,
    buffer: Vec<u8>,
    flushed_len: u64,
    _item: PhantomData<T>,
}

impl<T: Spill> TempFdArray<T> {
    fn new() -> io::Result<TempFdArray<T>> {
        Ok(Self {
            file: NamedTempFile::new()?,
            buffer: Vec::with_capacity(BUFFER_SIZE),
            flushed_len: 0,
            _item: PhantomData,
        })
    }

    fn clear(&mut self) -> io::Result<()> {
        self.buffer.clear();
        self.flushed_len = 0;
        self.file.as_file().set_len(0)?;
        self.file.seek(SeekFrom::Start(0))?;
        Ok(())
    }

    fn flush_buffer(&mut self) -> io::Result<()> {
        // Counted before writing so that a failed write is reported by `for_each`.
        self.flushed_len += self.buffer.len() as u64;
        let result = self.file.write_all(&self.buffer);
        self.buffer.clear();
        result
    }

    fn push(&mut self, entry: T) -> io::Result<()> {
        if self.buffer.len() + T::MAX_ENCODED_LEN > BUFFER_SIZE {
            self.flush_buffer()?;
        }

        entry.encode(&mut self.buffer)
    }

    fn for_each(&self, mut f: impl FnMut(&T)) -> io::Result<()> {
        let mut buffered = self.buffer.as_slice();
        while !buffered.is_empty() {
            f(&T::decode(&mut buffered)?);
        }

        let mut flushed = BufReader::new(self.file.reopen()?).take(self.flushed_len);
        while flushed.limit() > 0 {
            f(&T::decode(&mut flushed)?);
        }

        Ok(())
    }
}

pub struct Collector<T: Hash + Eq + 'static> {
    map: HashCounter<T>,
    temp_array: TempFdArray<Entry<T>>,
}

impl<T: Hash + Eq + Default + Debug + Spill + 'static> Collector<T> {
    pub fn new() -> io::Result<Self> {
        Ok(Self {
            map: HashCounter::<T>::default(),
            temp_array: TempFdArray::<Entry<T>>::new()?,
        })
    }
}

impl<T: Hash + Eq + Spill + 'static> Collector<T> {
    pub fn clear(&mut self) -> io::Result<()> {
        self.map.clear();
        self.temp_array.clear()?;
        Ok(())
    }

    pub fn add(&mut self, key: T, count: isize) -> io::Result<()> {
        if let Some(evict) = self.map.add(key, count) {
            self.temp_array.push(evict)?;
        }

        Ok(())
    }

    pub fn for_each(&self, mut f: impl FnMut(&Entry<T>)) -> io::Result<()> {
        self.map.iter().for_each(&mut f);
        self.temp_array.for_each(f)
    }

    #[cfg(test)]
    pub fn flushed_to_disk(&self) -> u64 {
        self.temp_array.flushed_len
    }
}

#[cfg(test)]
mod test_utils {
    use super::*;
    use std::collections::BTreeMap;

    pub fn add_map<T: std::cmp::Ord + Copy>(hashmap: &mut BTreeMap<T, isize>, entry: &Entry<T>) {
        match hashmap.get_mut(&entry.item) {
            None => {
                hashmap.insert(entry.item, entry.count);
            }
            Some(count) => *count += entry.count,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::pprofrs::backtrace::framehop_unwinder::Frame;
    use crate::backend::pprofrs::frames::UnresolvedFrames;
    use crate::backend::pprofrs::{MAX_DEPTH, MAX_THREAD_NAME};
    use std::collections::BTreeMap;
    use std::time::{Duration, SystemTime};

    macro_rules! impl_spill_for_int {
        ($($t:ty),*) => {$(
            impl Spill for $t {
                const MAX_ENCODED_LEN: usize = std::mem::size_of::<$t>();

                fn encode(&self, out: &mut impl Write) -> io::Result<()> {
                    out.write_all(&self.to_ne_bytes())
                }

                fn decode(input: &mut impl Read) -> io::Result<Self> {
                    Ok(<$t>::from_ne_bytes(read_array(input)?))
                }
            }
        )*};
    }

    impl_spill_for_int!(u16, i32, u32, u64, usize);

    #[test]
    fn stack_hash_counter() {
        let mut stack_hash_counter = HashCounter::<usize>::default();
        stack_hash_counter.add(0, 1);
        stack_hash_counter.add(1, 1);
        stack_hash_counter.add(1, 1);

        stack_hash_counter.iter().for_each(|item| {
            if item.item == 0 {
                assert_eq!(item.count, 1);
            } else if item.item == 1 {
                assert_eq!(item.count, 2);
            } else {
                unreachable!();
            }
        });
    }

    #[test]
    fn evict_test() {
        let mut stack_hash_counter = HashCounter::<usize>::default();
        let mut real_map = BTreeMap::new();

        for item in 0..(1 << 10) * 4 {
            for _ in 0..(item % 4) {
                match stack_hash_counter.add(item, 1) {
                    None => {}
                    Some(evict) => {
                        test_utils::add_map(&mut real_map, &evict);
                    }
                }
            }
        }

        stack_hash_counter.iter().for_each(|entry| {
            test_utils::add_map(&mut real_map, entry);
        });

        for item in 0..(1 << 10) * 4 {
            let count = (item % 4) as isize;
            match real_map.get(&item) {
                Some(item) => {
                    assert_eq!(*item, count);
                }
                None => {
                    assert_eq!(count, 0);
                }
            }
        }
    }

    #[test]
    fn collector_test() {
        let mut collector = Collector::new().unwrap();
        let mut real_map = BTreeMap::new();

        for item in 0..(1 << 12) * 4 {
            for _ in 0..(item % 4) {
                collector.add(item, 1).unwrap();
            }
        }

        collector
            .for_each(|entry| test_utils::add_map(&mut real_map, entry))
            .unwrap();

        for item in 0..(1 << 12) * 4 {
            let count = (item % 4) as isize;
            match real_map.get(&item) {
                Some(value) => {
                    assert_eq!(count, *value);
                }
                None => {
                    assert_eq!(count, 0);
                }
            }
        }
    }

    #[derive(Debug, Hash, Eq, PartialEq, PartialOrd, Ord, Default, Clone, Copy)]
    struct AlignTest {
        a: u16,
        b: u32,
        c: u64,
        d: u64,
    }

    impl Spill for AlignTest {
        const MAX_ENCODED_LEN: usize = 2 + 4 + 8 + 8;

        fn encode(&self, out: &mut impl Write) -> io::Result<()> {
            self.a.encode(out)?;
            self.b.encode(out)?;
            self.c.encode(out)?;
            self.d.encode(out)
        }

        fn decode(input: &mut impl Read) -> io::Result<Self> {
            Ok(AlignTest {
                a: Spill::decode(input)?,
                b: Spill::decode(input)?,
                c: Spill::decode(input)?,
                d: Spill::decode(input)?,
            })
        }
    }

    // collector_align_test uses a bigger item to test the alignment of the collector
    #[test]
    fn collector_align_test() {
        let mut collector = Collector::new().unwrap();
        let mut real_map = BTreeMap::new();

        for item in 0..(1 << 12) * 4 {
            for _ in 0..(item % 4) {
                collector
                    .add(
                        AlignTest {
                            a: item as u16,
                            b: item as u32,
                            c: item as u64,
                            d: item as u64,
                        },
                        1,
                    )
                    .unwrap();
            }
        }

        collector
            .for_each(|entry| test_utils::add_map(&mut real_map, entry))
            .unwrap();

        for item in 0..(1 << 12) * 4 {
            let count = (item % 4) as isize;
            let align_item = AlignTest {
                a: item as u16,
                b: item as u32,
                c: item as u64,
                d: item as u64,
            };
            match real_map.get(&align_item) {
                Some(value) => {
                    assert_eq!(count, *value);
                }
                None => {
                    assert_eq!(count, 0);
                }
            }
        }
    }

    fn assert_entries<T: Ord + Copy + Debug>(
        for_each: impl FnOnce(&mut dyn FnMut(&Entry<T>)) -> io::Result<()>,
        expected: Vec<Entry<T>>,
    ) {
        let mut actual: Vec<(T, isize)> = Vec::new();
        for_each(&mut |e| actual.push((e.item, e.count))).unwrap();
        let mut expected: Vec<(T, isize)> = expected.iter().map(|e| (e.item, e.count)).collect();
        actual.sort();
        expected.sort();
        assert_eq!(actual, expected);
    }

    #[test]
    fn hash_counter_clear() {
        let mut counter = HashCounter::<usize>::default();
        counter.add(1, 1);
        counter.add(2, 3);

        assert_entries(
            |f| {
                counter.iter().for_each(f);
                Ok(())
            },
            vec![
                Entry {
                    item: 1usize,
                    count: 1,
                },
                Entry { item: 2, count: 3 },
            ],
        );

        counter.clear();

        assert_entries(
            |f| {
                counter.iter().for_each(f);
                Ok(())
            },
            vec![],
        );

        counter.add(42, 7);
        assert_entries(
            |f| {
                counter.iter().for_each(f);
                Ok(())
            },
            vec![Entry {
                item: 42usize,
                count: 7,
            }],
        );
    }

    #[test]
    fn temp_fd_array_clear() {
        let mut arr = TempFdArray::<Entry<usize>>::new().unwrap();
        let mut expected: Vec<Entry<usize>> = Vec::new();
        let buffer_length = BUFFER_SIZE / Entry::<usize>::MAX_ENCODED_LEN;

        for i in 0..=(buffer_length + 10) {
            arr.push(Entry { item: i, count: 1 }).unwrap();
            expected.push(Entry { item: i, count: 1 });
        }
        assert!(arr.flushed_len > 0);

        assert_entries(|f| arr.for_each(f), expected);

        arr.clear().unwrap();

        assert_eq!(arr.buffer.len(), 0);
        assert_eq!(arr.flushed_len, 0);
        assert_entries(|f| arr.for_each(f), vec![]);

        let mut expected_reuse: Vec<Entry<usize>> = Vec::new();
        for i in 0..=(buffer_length + 10) {
            arr.push(Entry { item: i, count: 2 }).unwrap();
            expected_reuse.push(Entry { item: i, count: 2 });
        }
        assert!(arr.flushed_len > 0);
        assert_entries(|f| arr.for_each(f), expected_reuse);
    }

    #[test]
    fn collector_clear_with_disk_eviction() {
        let mut collector = Collector::<usize>::new().unwrap();

        let n = BUCKETS * BUCKETS_ASSOCIATIVITY * 4;
        let mut expected_before: Vec<Entry<usize>> = Vec::new();
        for item in 0..n {
            collector.add(item, 1).unwrap();
            expected_before.push(Entry { item, count: 1 });
        }

        assert!(collector.flushed_to_disk() > 0);
        assert_entries(|f| collector.for_each(f), expected_before);

        collector.clear().unwrap();

        assert_entries(|f| collector.for_each(f), vec![]);

        let mut expected_reuse: Vec<Entry<usize>> = Vec::new();
        for item in 0..10 {
            collector.add(item, 2).unwrap();
            expected_reuse.push(Entry { item, count: 2 });
        }
        assert_entries(|f| collector.for_each(f), expected_reuse);
    }

    #[test]
    fn unresolved_frames_survive_spill() {
        let sample = |i: usize| {
            let depth = i % (MAX_DEPTH + 1);
            let offset = Duration::new(i as u64, 239);
            UnresolvedFrames::new(
                (0..depth).map(|ip| Frame { ip: i + ip }).collect(),
                &[b't'; MAX_THREAD_NAME][..i % (MAX_THREAD_NAME + 1)],
                i as u64,
                if i % 2 == 0 {
                    SystemTime::UNIX_EPOCH + offset
                } else {
                    SystemTime::UNIX_EPOCH - offset
                },
            )
        };
        let fields = |frames: &UnresolvedFrames| {
            (
                frames.thread_id,
                frames.frames.iter().map(|f| f.ip).collect::<Vec<_>>(),
                frames.thread_name[..frames.thread_name_length].to_vec(),
                frames.sample_timestamp,
            )
        };

        let mut arr = TempFdArray::<Entry<UnresolvedFrames>>::new().unwrap();
        let capacity = arr.buffer.capacity();
        let mut expected = Vec::new();
        while arr.flushed_len == 0 || arr.buffer.len() < BUFFER_SIZE / 2 {
            let i = expected.len();
            expected.push((fields(&sample(i)), i as isize));
            arr.push(Entry {
                item: sample(i),
                count: i as isize,
            })
            .unwrap();
        }
        assert_eq!(arr.buffer.capacity(), capacity);

        let mut actual = Vec::new();
        arr.for_each(|e| actual.push((fields(&e.item), e.count)))
            .unwrap();
        actual.sort();
        assert_eq!(actual, expected);
    }

    #[test]
    fn unresolved_frames_encoded_len_is_bounded() {
        let frames = UnresolvedFrames::new(
            (0..MAX_DEPTH).map(|ip| Frame { ip }).collect(),
            &[b't'; MAX_THREAD_NAME],
            239,
            SystemTime::now(),
        );
        let mut encoded = Vec::new();
        frames.encode(&mut encoded).unwrap();
        assert_eq!(encoded.len(), UnresolvedFrames::MAX_ENCODED_LEN);
    }

    #[test]
    fn truncated_spill_file_is_an_error() {
        let mut arr = TempFdArray::<Entry<usize>>::new().unwrap();
        while arr.flushed_len == 0 {
            arr.push(Entry { item: 1, count: 1 }).unwrap();
        }
        arr.file.as_file().set_len(arr.flushed_len - 1).unwrap();

        let err = arr.for_each(|_| {}).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::UnexpectedEof);
    }
}
