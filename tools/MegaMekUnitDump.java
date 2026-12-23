import java.io.*; import java.nio.file.*; import java.util.*; import java.util.stream.*;
import megamek.common.loaders.*; import megamek.common.units.*; import megamek.common.equipment.*;
import megamek.common.battleValue.*; import megamek.client.ui.clientGUI.calculationReport.*;
public class MegaMekUnitDump { public static void main(String[] a) throws Exception {
  EquipmentType.initializeTypes();
  PrintStream o=new PrintStream(new FileOutputStream(a[1]),false,"UTF-8"); PrintStream rep=new PrintStream(new FileOutputStream(a[2]),false,"UTF-8");
  Path root=Paths.get(a[0]); List<Path> l; try(Stream<Path> s=Files.walk(root)){ l=s.filter(p->p.toString().endsWith(".blk")).sorted().collect(Collectors.toList()); }
  for(Path p:l){ String n=root.relativize(p).toString(); try { Entity e=new MekFileParser(p.toFile()).getEntity();
    if(e instanceof Aero && !(e instanceof ConvFighter)) { if(e instanceof Dropship||e instanceof Jumpship||e instanceof SmallCraft) continue; }
    TextCalculationReport r=new TextCalculationReport(); int bv=BVCalculator.getBVCalculator(e).calculateBV(true,true,r);
    StringBuilder b=new StringBuilder(); b.append(n).append('\t').append(e.getClass().getSimpleName()).append('\t').append(e.getMovementMode()).append('\t').append(e.getWeight()).append('\t').append(e.getWalkMP()).append('\t').append(e.getRunMP()).append('\t').append(e.getJumpMP()).append('\t').append(bv).append('\t');
    for(int i=0;i<e.locations();i++) b.append(e.getLocationName(i)).append('=').append(e.getOArmor(i)).append('/').append(e.getOInternal(i)).append(';');
    b.append('\t'); for(Mounted<?> m:e.getEquipment()) b.append(m.getType().getInternalName()).append('@').append(m.getLocation()<0?"-":e.getLocationName(m.getLocation())).append(m.isRearMounted()?"(R)":"").append(m.isSponsonTurretMounted()?"(S)":"").append(m.isPintleTurretMounted()?"(P)":"").append(m.getType() instanceof AmmoType?":"+m.getBaseShotsLeft():"").append(';');
    o.println(b); rep.println("#### "+n); rep.println(r.toString()); }
   catch(Throwable t){ o.println(n+"\tERROR\t"+t.toString().replace('\n',' ')); } }
  o.close(); rep.close(); java.lang.System.exit(0); } }
