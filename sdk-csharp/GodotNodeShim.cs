using System.Numerics;

namespace Vane.Sdk;

/// <summary>
/// Godot 4 Node3D-compatible shim translating `_Ready` / `_PhysicsProcess` callbacks cleanly onto
/// Project Vane's `vane:game@0.1.0` fixed 60 Hz simulation tick.
/// </summary>
public abstract class GodotNodeShim
{
    public ulong EntityId { get; }
    public Vector3 Position { get; set; } = Vector3.Zero;
    public Quaternion Quaternion { get; set; } = Quaternion.Identity;
    private bool _readyCalled;

    protected GodotNodeShim(ulong entityId) => EntityId = entityId;

    public virtual void _Ready() { }
    public virtual void _PhysicsProcess(double delta) { }

    public void StepPhysicsTick(double fixedDelta = 1.0 / 60.0)
    {
        if (!_readyCalled)
        {
            _Ready();
            _readyCalled = true;
        }
        _PhysicsProcess(fixedDelta);
    }
}
