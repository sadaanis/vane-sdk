using System;
using System.Collections.Generic;
using System.Numerics;

namespace Vane.Sdk;

/// <summary>
/// Portable Transform shim translating Unity Transform state into Project Vane host commands.
/// </summary>
public sealed class VaneTransform
{
    public ulong EntityId { get; }
    public Vector3 Position { get; set; } = Vector3.Zero;
    public Quaternion Rotation { get; set; } = Quaternion.Identity;
    public float UniformScale { get; set; } = 1.0f;

    public VaneTransform(ulong entityId) => EntityId = entityId;
}

/// <summary>
/// Unity-compatible MonoBehaviour shim targeting the `vane:game@0.1.0` 60 Hz guest runtime.
/// </summary>
public abstract class MonoBehaviourShim
{
    public VaneTransform Transform { get; }
    private bool _started;

    protected MonoBehaviourShim(ulong entityId) => Transform = new VaneTransform(entityId);

    public virtual void Start() { }
    public virtual void Update(float deltaSeconds) { }
    public virtual void FixedUpdate(float fixedDeltaSeconds) { }

    public void StepTick(float fixedDeltaSeconds = 1.0f / 60.0f)
    {
        if (!_started)
        {
            Start();
            _started = true;
        }
        FixedUpdate(fixedDeltaSeconds);
        Update(fixedDeltaSeconds);
    }
}

/// <summary>
/// Lightweight host command accumulator emitted by C# WASM guest shims.
/// </summary>
public static class VaneHostBridge
{
    public static byte[] EncodeTransformCommand(VaneTransform t)
    {
        var buf = new List<byte>(56);
        buf.AddRange(BitConverter.GetBytes((ushort)0x0001));
        buf.AddRange(BitConverter.GetBytes((ushort)0));
        buf.AddRange(BitConverter.GetBytes((uint)48));
        buf.AddRange(BitConverter.GetBytes(t.EntityId));
        buf.AddRange(BitConverter.GetBytes(t.Position.X));
        buf.AddRange(BitConverter.GetBytes(t.Position.Y));
        buf.AddRange(BitConverter.GetBytes(t.Position.Z));
        buf.AddRange(BitConverter.GetBytes(t.Rotation.X));
        buf.AddRange(BitConverter.GetBytes(t.Rotation.Y));
        buf.AddRange(BitConverter.GetBytes(t.Rotation.Z));
        buf.AddRange(BitConverter.GetBytes(t.Rotation.W));
        buf.AddRange(BitConverter.GetBytes(t.UniformScale));
        return buf.ToArray();
    }
}
