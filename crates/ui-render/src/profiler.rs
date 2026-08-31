use std::time::Instant;
use wgpu::{self, util::DeviceExt};

const NUM_TIMESTAMPS_PER_PASS: u64 = 2;
const TIMESTAMP_SIZE: u64 = std::mem::size_of::<u64>() as u64;
pub const TIMESTAMP_BUFFER_SIZE: u64 = NUM_TIMESTAMPS_PER_PASS * TIMESTAMP_SIZE;
const NUM_READBACK_SLOTS: usize = 3;

struct CpuProfiler {
    frame_time: [f32; 60],
    frame_time_index: std::sync::atomic::AtomicUsize,
    current_frame_begin: Instant,
}

enum ReadbackBufferState {
    PendingWrite,
    Writable,
}

struct GpuProfiler {
    timestamp_write_buffer: wgpu::Buffer,
    timestamp_readback_buffers: [wgpu::Buffer; NUM_READBACK_SLOTS],
    timestamp_readback_buffers_state: std::sync::RwLock<[ReadbackBufferState; NUM_READBACK_SLOTS]>,
    timestamp_query_set: wgpu::QuerySet,
    frame_time: [f32; 60],
    frame_time_index: std::sync::atomic::AtomicUsize,
    tx: std::sync::mpsc::Sender<usize>,
    rx: std::sync::mpsc::Receiver<usize>,
}

pub struct Profiler {
    has_timestamp_feature: bool,
    cpu: CpuProfiler,
    gpu: Option<GpuProfiler>,
}

pub struct TimestampWriteData<'a> {
    pub resolve_buffer: &'a wgpu::Buffer,
    pub readback_buffer: &'a wgpu::Buffer,
    pub query_set: &'a wgpu::QuerySet,
    pub readback_slot_index: usize,
    pub sender: std::sync::mpsc::Sender<usize>,
}

pub fn get_required_timestamp_features() -> wgpu::Features {
    wgpu::Features::TIMESTAMP_QUERY | wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS
}

impl Profiler {
    pub fn new(device: &wgpu::Device) -> Self {
        let has_timestamp_feature = device.features().contains(get_required_timestamp_features());

        let gpu_profiler = {
            if !has_timestamp_feature {
                println!("no timestamp feature");
                None
            } else {
                let timestamp_write_buffer = device.create_buffer(&wgpu::BufferDescriptor{
                    label: Some("rect-renderer-timestamp-write-buffer"),
                    size: TIMESTAMP_BUFFER_SIZE,
                    usage: wgpu::BufferUsages::COPY_SRC | wgpu::BufferUsages::QUERY_RESOLVE,
                    mapped_at_creation: false,
                });

                let timestamp_readback_buffers: [wgpu::Buffer; NUM_READBACK_SLOTS] = std::array::from_fn(|i| {
                    let contents: [u8; TIMESTAMP_BUFFER_SIZE as usize] = [0u8; TIMESTAMP_BUFFER_SIZE as usize];

                    device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                        label: Some(&format!("profiler-timestamp-readback-buffer-{}", i)),
                        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                        contents: &contents,
                    })
                });

                let timestamp_query_set = device.create_query_set(&wgpu::QuerySetDescriptor{
                    label: Some("profiler-query-set"),
                    ty: wgpu::QueryType::Timestamp,
                    count: 2,
                });

                let channel = std::sync::mpsc::channel::<usize>();

                Some(GpuProfiler {
                    timestamp_query_set,
                    timestamp_readback_buffers,
                    timestamp_readback_buffers_state: std::sync::RwLock::new(std::array::from_fn(|_| ReadbackBufferState::Writable)),
                    timestamp_write_buffer,
                    frame_time: [0.0; 60],
                    frame_time_index: 0.into(),
                    tx: channel.0,
                    rx: channel.1,
                })
            }
        };

        Self {
            has_timestamp_feature,
            gpu: gpu_profiler,
            cpu: CpuProfiler {
                frame_time: [0.0f32; 60],
                frame_time_index: 0.into(),
                current_frame_begin: Instant::now(),
            },
        }
    }

    pub fn cpu_frame_begin(&mut self) {
        self.cpu.current_frame_begin = Instant::now();
    }

    pub fn cpu_frame_end(&mut self) {
        let end = Instant::now();
        let frame_time = end - self.cpu.current_frame_begin;
        let frame_time_ms = frame_time.as_nanos() as f32 / (10u32.pow(6) as f32);

        let index = self.cpu.frame_time_index.update(
            std::sync::atomic::Ordering::Relaxed,
            std::sync::atomic::Ordering::Relaxed,
            |index| (index + 1) % 60
        );
        self.cpu.frame_time[index] = frame_time_ms;
    }

    pub fn get_query_set(&self) -> &wgpu::QuerySet {
        &self.gpu.as_ref().unwrap().timestamp_query_set
    }

    pub fn get_timestamp_write_data<'a>(&'a mut self) -> Option<TimestampWriteData<'a>> {
        if !self.has_timestamp_feature() {
            return None;
        }
        
        let gpu = self.gpu.as_mut().unwrap();
        let write_buffer = &gpu.timestamp_write_buffer;
        let read_buffers_state = gpu.timestamp_readback_buffers_state
            .get_mut()
            .expect("poisoned");

        let mut read_buffer_index: usize = 0;
        let read_buffer: Option<&wgpu::Buffer> = {
            let mut ret = None;
        
            for i in 0..NUM_READBACK_SLOTS {
                if let ReadbackBufferState::Writable = read_buffers_state[i] {
                    ret = Some(&gpu.timestamp_readback_buffers[i]);
                    read_buffers_state[i] = ReadbackBufferState::PendingWrite;
                    read_buffer_index = i;

                    break;
                }
            }

            ret
        };

        if let Some(rb) = read_buffer {
            Some(TimestampWriteData{
                resolve_buffer: write_buffer,
                readback_buffer: rb,
                readback_slot_index: read_buffer_index,
                query_set: &gpu.timestamp_query_set,
                sender: gpu.tx.clone(),
            })
        } else {
            None
        }

        // (write_buffer, read_buffer, &gpu.timestamp_query_set, read_buffer_index, gpu.tx.clone())
    }

    pub fn update_gpu_timestamps(&mut self, queue: &wgpu::Queue) {
        if !self.has_timestamp_feature {
            return;
        }
    
        let gpu = self.gpu.as_mut().unwrap();
        let read_buffers_state = gpu.timestamp_readback_buffers_state
            .get_mut()
            .expect("poisoned");
        let read_buffers = &gpu.timestamp_readback_buffers;

        while let Ok(index) = gpu.rx.try_recv() {
            let mr = read_buffers[index].slice(..).get_mapped_range();
            let timestamps: &[u64] = bytemuck::cast_slice(&mr);
            let num_ticks = timestamps[1] - timestamps[0];
            let ns_per_tick = queue.get_timestamp_period();
            let time_taken_ns = num_ticks as f32 * ns_per_tick;
            let frame_time_ms = time_taken_ns / (10u32.pow(6) as f32);
            let frame_time_index = gpu.frame_time_index.update(
                std::sync::atomic::Ordering::Relaxed,
                std::sync::atomic::Ordering::Relaxed,
                |index| (index + 1) % 60
            );

            gpu.frame_time[frame_time_index] = frame_time_ms;

            drop(mr);
            read_buffers[index].unmap();       
            read_buffers_state[index] = ReadbackBufferState::Writable;
        }
    }

    pub fn get_current_readback_buffer(&mut self) -> &wgpu::Buffer {
        let gpu = self.gpu.as_mut().unwrap();
        let buffers_state = gpu.timestamp_readback_buffers_state
            .get_mut()
            .expect("timestamp readback buffers state is poisoned");

        for i in 0..NUM_READBACK_SLOTS {
            if let ReadbackBufferState::Writable = buffers_state[i] {
                return &gpu.timestamp_readback_buffers[i];
            }
        }

        panic!("no readback buffers available to write. This should not be possible");
    }

    pub fn has_timestamp_feature(&self) -> bool {
        self.has_timestamp_feature
    }

    pub fn format(&self) -> String {
        let cpu_time = {
            let mut sum: f64 = 0.0;
            self.cpu.frame_time.iter().for_each(|v| sum += *v as f64);

            let avg = sum / 60.0;

            avg
        };
    
        let gpu_time = if let Some(gpu) = self.gpu.as_ref() {
            let mut sum: f64 = 0.0;

            gpu.frame_time.iter().for_each(|v| sum += *v as f64);
    
            let avg = sum / 60.0;
        
            format!("gpu ms: {:.2} ms", avg)
        } else {
            format!("gpu ms: n/a")
        };

        format!("cpu ms: {:.2} ms | {}", cpu_time, gpu_time)
    }
}
