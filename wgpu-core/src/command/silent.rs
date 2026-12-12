//! An encoder that records nothing.
//!
//! The renderer of a phone app pays its driver for every native command buffer in a submission,
//! and [`super::InnerCommandEncoder`] makes one for every pass, because the transitions a pass
//! needs are only known once it is recorded. Where passes share one command buffer, each pass is
//! read once through this encoder first, for those transitions, and then recorded for real.

use alloc::{boxed::Box, vec::Vec};
use core::ops::Range;

/// What [`SilentEncoder`] hands back in place of a command buffer.
pub(super) struct SilentBuffer;

impl hal::DynCommandBuffer for SilentBuffer {}

impl core::fmt::Debug for SilentBuffer {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("SilentBuffer")
    }
}

impl hal::DynResource for SilentBuffer {
    fn as_any(&self) -> &dyn core::any::Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn core::any::Any {
        self
    }
}

/// An encoder every call on which records nothing and succeeds.
pub(super) struct SilentEncoder;

impl core::fmt::Debug for SilentEncoder {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("SilentEncoder")
    }
}

impl hal::DynResource for SilentEncoder {
    fn as_any(&self) -> &dyn core::any::Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn core::any::Any {
        self
    }
}

impl hal::DynCommandEncoder for SilentEncoder {
    unsafe fn begin_encoding(&mut self, _label: hal::Label) -> Result<(), hal::DeviceError> {
        Ok(())
    }

    unsafe fn discard_encoding(&mut self) {}

    unsafe fn end_encoding(&mut self) -> Result<Box<dyn hal::DynCommandBuffer>, hal::DeviceError> {
        Ok(Box::new(SilentBuffer))
    }

    unsafe fn reset_all(&mut self, _command_buffers: Vec<Box<dyn hal::DynCommandBuffer>>) {}

    unsafe fn transition_buffers(
        &mut self,
        _barriers: &[hal::BufferBarrier<'_, dyn hal::DynBuffer>],
    ) {
    }

    unsafe fn transition_textures(
        &mut self,
        _barriers: &[hal::TextureBarrier<'_, dyn hal::DynTexture>],
    ) {
    }

    unsafe fn clear_buffer(&mut self, _buffer: &dyn hal::DynBuffer, _range: hal::MemoryRange) {}

    unsafe fn copy_buffer_to_buffer(
        &mut self,
        _src: &dyn hal::DynBuffer,
        _dst: &dyn hal::DynBuffer,
        _regions: &[hal::BufferCopy],
    ) {
    }

    unsafe fn copy_texture_to_texture(
        &mut self,
        _src: &dyn hal::DynTexture,
        _src_usage: wgt::TextureUses,
        _dst: &dyn hal::DynTexture,
        _regions: &[hal::TextureCopy],
    ) {
    }

    unsafe fn copy_buffer_to_texture(
        &mut self,
        _src: &dyn hal::DynBuffer,
        _dst: &dyn hal::DynTexture,
        _regions: &[hal::BufferTextureCopy],
    ) {
    }

    unsafe fn copy_texture_to_buffer(
        &mut self,
        _src: &dyn hal::DynTexture,
        _src_usage: wgt::TextureUses,
        _dst: &dyn hal::DynBuffer,
        _regions: &[hal::BufferTextureCopy],
    ) {
    }

    unsafe fn set_bind_group(
        &mut self,
        _layout: &dyn hal::DynPipelineLayout,
        _index: u32,
        _group: &dyn hal::DynBindGroup,
        _dynamic_offsets: &[wgt::DynamicOffset],
    ) {
    }

    unsafe fn set_immediates(
        &mut self,
        _layout: &dyn hal::DynPipelineLayout,
        _offset_bytes: u32,
        _data: &[u32],
    ) {
    }

    unsafe fn insert_debug_marker(&mut self, _label: &str) {}

    unsafe fn begin_debug_marker(&mut self, _group_label: &str) {}

    unsafe fn end_debug_marker(&mut self) {}

    unsafe fn begin_query(&mut self, _set: &dyn hal::DynQuerySet, _index: u32) {}

    unsafe fn end_query(&mut self, _set: &dyn hal::DynQuerySet, _index: u32) {}

    unsafe fn write_timestamp(&mut self, _set: &dyn hal::DynQuerySet, _index: u32) {}

    unsafe fn reset_queries(&mut self, _set: &dyn hal::DynQuerySet, _range: Range<u32>) {}

    unsafe fn copy_query_results(
        &mut self,
        _set: &dyn hal::DynQuerySet,
        _range: Range<u32>,
        _buffer: &dyn hal::DynBuffer,
        _offset: wgt::BufferAddress,
        _stride: wgt::BufferSize,
    ) {
    }

    unsafe fn begin_render_pass(
        &mut self,
        _desc: &hal::RenderPassDescriptor<dyn hal::DynQuerySet, dyn hal::DynTextureView>,
    ) -> Result<(), hal::DeviceError> {
        Ok(())
    }

    unsafe fn end_render_pass(&mut self) {}

    unsafe fn set_render_pipeline(&mut self, _pipeline: &dyn hal::DynRenderPipeline) {}

    unsafe fn set_index_buffer<'a>(
        &mut self,
        _binding: hal::BufferBinding<'a, dyn hal::DynBuffer, wgt::BufferAddress>,
        _format: wgt::IndexFormat,
    ) {
    }

    unsafe fn set_vertex_buffer<'a>(
        &mut self,
        _index: u32,
        _binding: hal::BufferBinding<'a, dyn hal::DynBuffer, wgt::BufferAddress>,
    ) {
    }

    unsafe fn set_viewport(&mut self, _rect: &hal::Rect<f32>, _depth_range: Range<f32>) {}

    unsafe fn set_scissor_rect(&mut self, _rect: &hal::Rect<u32>) {}

    unsafe fn set_stencil_reference(&mut self, _value: u32) {}

    unsafe fn set_blend_constants(&mut self, _color: &[f32; 4]) {}

    unsafe fn draw(
        &mut self,
        _first_vertex: u32,
        _vertex_count: u32,
        _first_instance: u32,
        _instance_count: u32,
    ) {
    }

    unsafe fn draw_indexed(
        &mut self,
        _first_index: u32,
        _index_count: u32,
        _base_vertex: i32,
        _first_instance: u32,
        _instance_count: u32,
    ) {
    }

    unsafe fn draw_mesh_tasks(
        &mut self,
        _group_count_x: u32,
        _group_count_y: u32,
        _group_count_z: u32,
    ) {
    }

    unsafe fn draw_indirect(
        &mut self,
        _buffer: &dyn hal::DynBuffer,
        _offset: wgt::BufferAddress,
        _draw_count: u32,
    ) {
    }

    unsafe fn draw_indexed_indirect(
        &mut self,
        _buffer: &dyn hal::DynBuffer,
        _offset: wgt::BufferAddress,
        _draw_count: u32,
    ) {
    }

    unsafe fn draw_mesh_tasks_indirect(
        &mut self,
        _buffer: &dyn hal::DynBuffer,
        _offset: wgt::BufferAddress,
        _draw_count: u32,
    ) {
    }

    unsafe fn draw_indirect_count(
        &mut self,
        _buffer: &dyn hal::DynBuffer,
        _offset: wgt::BufferAddress,
        _count_buffer: &dyn hal::DynBuffer,
        _count_offset: wgt::BufferAddress,
        _max_count: u32,
    ) {
    }

    unsafe fn draw_indexed_indirect_count(
        &mut self,
        _buffer: &dyn hal::DynBuffer,
        _offset: wgt::BufferAddress,
        _count_buffer: &dyn hal::DynBuffer,
        _count_offset: wgt::BufferAddress,
        _max_count: u32,
    ) {
    }

    unsafe fn draw_mesh_tasks_indirect_count(
        &mut self,
        _buffer: &dyn hal::DynBuffer,
        _offset: wgt::BufferAddress,
        _count_buffer: &dyn hal::DynBuffer,
        _count_offset: wgt::BufferAddress,
        _max_count: u32,
    ) {
    }

    unsafe fn encode_deferred_multi_draws(&mut self) {}

    unsafe fn begin_compute_pass(
        &mut self,
        _desc: &hal::ComputePassDescriptor<dyn hal::DynQuerySet>,
    ) {
    }

    unsafe fn end_compute_pass(&mut self) {}

    unsafe fn set_compute_pipeline(&mut self, _pipeline: &dyn hal::DynComputePipeline) {}

    unsafe fn dispatch_workgroups(&mut self, _count: [u32; 3]) {}

    unsafe fn dispatch_workgroups_indirect(
        &mut self,
        _buffer: &dyn hal::DynBuffer,
        _offset: wgt::BufferAddress,
    ) {
    }

    unsafe fn begin_ray_tracing_pass(&mut self, _desc: &hal::RayTracingPassDescriptor) {}

    unsafe fn end_ray_tracing_pass(&mut self) {}

    unsafe fn trace_rays(
        &mut self,
        _count: [u32; 3],
        _ray_generation_group_data: hal::PipelineGroupData<dyn hal::DynBuffer>,
        _miss_group_data: hal::PipelineGroupData<dyn hal::DynBuffer>,
        _intersection_group_data: hal::PipelineGroupData<dyn hal::DynBuffer>,
    ) {
    }

    unsafe fn trace_rays_indirect(
        &mut self,
        _buffer: &dyn hal::DynBuffer,
        _offset: wgt::BufferAddress,
        _ray_generation_group_data: hal::PipelineGroupData<dyn hal::DynBuffer>,
        _miss_group_data: hal::PipelineGroupData<dyn hal::DynBuffer>,
        _intersection_group_data: hal::PipelineGroupData<dyn hal::DynBuffer>,
    ) {
    }

    unsafe fn set_ray_tracing_pipeline(&mut self, _pipeline: &dyn hal::DynRayTracingPipeline) {}

    unsafe fn build_acceleration_structures<'a>(
        &mut self,
        _descriptors: &'a [hal::BuildAccelerationStructureDescriptor<
            'a,
            dyn hal::DynBuffer,
            dyn hal::DynAccelerationStructure,
        >],
    ) {
    }

    unsafe fn place_acceleration_structure_barrier(
        &mut self,
        _barrier: hal::AccelerationStructureBarrier,
    ) {
    }

    unsafe fn copy_acceleration_structure_to_acceleration_structure(
        &mut self,
        _src: &dyn hal::DynAccelerationStructure,
        _dst: &dyn hal::DynAccelerationStructure,
        _copy: wgt::AccelerationStructureCopy,
    ) {
    }

    unsafe fn read_acceleration_structure_compact_size(
        &mut self,
        _acceleration_structure: &dyn hal::DynAccelerationStructure,
        _buf: &dyn hal::DynBuffer,
    ) {
    }

    unsafe fn set_acceleration_structure_dependencies(
        &self,
        _command_buffers: &[Box<dyn hal::DynCommandBuffer>],
        _dependencies: &[&dyn hal::DynAccelerationStructure],
    ) {
    }
}
