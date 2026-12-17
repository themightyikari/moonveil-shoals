"""Build six original shore stones from subdivided octahedra. Requires only Python 3."""
from math import sqrt, sin, cos, copysign
from pathlib import Path
from struct import pack

def unit(v):
    length=sqrt(sum(x*x for x in v))
    return tuple(x/length for x in v)

def sub(a,b):
    return tuple(x-y for x,y in zip(a,b))

def cross(a,b):
    return tuple(a[i-2]*b[i-1]-a[i-1]*b[i-2] for i in range(3))

def stone(seed,steps):
    points=[(0,1,0),(0,-1,0),(1,0,0),(0,0,1),(-1,0,0),(0,0,-1)]
    faces=[]
    for j in range(4):
        a,b=2+j,2+(j+1)%4
        faces.extend([(0,b,a),(1,a,b)])
    for _ in range(steps):
        edges={}
        def midpoint(i,j):
            key=min(i,j),max(i,j)
            if key not in edges:
                edges[key]=len(points)
                points.append(unit([x+y for x,y in zip(points[i],points[j])]))
            return edges[key]
        new=[]
        for a,b,c in faces:
            d,e,f=midpoint(a,b),midpoint(b,c),midpoint(c,a)
            new.extend([(a,d,f),(b,e,d),(c,f,e),(d,e,f)])
        faces=new
    height,width,exponent,lean=[(.39,.74,.87,.07),(.51,.78,.76,-.11),(.45,.64,.98,-.06),(.48,.94,.68,.12),(.38,.84,.94,.16),(.54,.61,.83,-.16)][seed]
    def shape(q):
        x,y,z=(copysign(abs(w)**exponent,w) for w in q)
        r=1+.095*sin(3*x+seed)*cos(3*z+seed*.91)+.05*sin(6*z-y+seed)*sin(3*y-x)+.028*sin(9*x-4*z+seed)
        return ((x*r+lean*y-.07*z*z)*.93, height*(max(-.76,y*r)+.12*x-.06*z), width*(z*r+.09*x*y))
    pts=list(map(shape,points))
    normals=[[0,0,0] for _ in pts]
    for a,b,c in faces:
        normal=cross(sub(pts[b],pts[a]),sub(pts[c],pts[a]))
        for i in (a,b,c):
            for j in range(3):
                normals[i][j]+=normal[j]
    assert all(sum(x*y for x,y in zip(p,n))>0 for p,n in zip(pts,normals))
    return (pack('<HH',len(pts),len(faces)*3)
        +b''.join(pack('<6f',*p,*unit(n)) for p,n in zip(pts,normals))
        +b''.join(pack('<3H',*f) for f in faces))

if __name__ == '__main__':
    buf=bytearray(48)
    for j in range(12):
        buf[4*j:4*j+4]=pack('<I',len(buf))
        buf.extend(stone(j//2,2+j%2))
    Path(__file__).with_name("pebbles.bin").write_bytes(buf)
